use std::io::{ErrorKind, Read, Write};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use axum::http::StatusCode;
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};

use super::ssh::{self, SshSession};
use super::{Author, ChangeKind, FileChange, RemoteEntry, RemoteRepo};
use crate::git::file_rules::MAX_FILE_BYTES;
use crate::git::repo_settings::RepoUrl;
use crate::git::ApiError;
use crate::remote_hosts::resolve_remote_host;

const INDEX_FILE_NAME: &str = "typstdrive-index";
const FILE_MODE: &str = "100644";
const SYMLINK_MODE: &str = "120000";
const REMOVED_ENTRY: &str = "0 0000000000000000000000000000000000000000";
const PREFETCH_BATCH: usize = 500;

fn cache_root() -> PathBuf {
    std::env::var("GIT_CACHE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir().join("typstdrive-git"))
}

fn repo_dir(repo: &RemoteRepo) -> PathBuf {
    cache_root().join(&repo.cache_name)
}

fn create_cache_root() -> Result<(), ApiError> {
    let root = cache_root();
    std::fs::create_dir_all(&root).map_err(crate::server_errors::hidden)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o700)).map_err(crate::server_errors::hidden)?;
    }
    Ok(())
}

pub fn remove_cache(cache_name: &str) {
    let _ = std::fs::remove_dir_all(cache_root().join(cache_name));
}

/// A crash or kill during a sync skips `SshSession`'s cleanup and leaves an unencrypted private key in the cache.
pub fn remove_leftover_ssh_sessions() {
    remove_ssh_sessions(&cache_root());
}

fn remove_ssh_sessions(root: &Path) {
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        if entry.file_name().to_string_lossy().starts_with(ssh::SESSION_PREFIX) && entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

pub(super) fn checked_addresses(url: &RepoUrl) -> Result<Vec<SocketAddr>, ApiError> {
    resolve_remote_host(&url.host_and_port()).map_err(|error| match error.kind() {
        ErrorKind::PermissionDenied => (StatusCode::BAD_REQUEST, "The repository must be on a public address".to_string()),
        _ => (StatusCode::BAD_GATEWAY, format!("Could not find the Git server {}", url.host_name())),
    })
}

fn pinned_resolve(repo: &RemoteRepo) -> Result<Option<String>, ApiError> {
    let addresses = checked_addresses(&repo.url)?;
    let host = repo.url.host_name();
    if host.starts_with('[') || host.parse::<std::net::IpAddr>().is_ok() {
        return Ok(None);
    }
    let port = addresses.first().map(SocketAddr::port).unwrap_or(443);
    let listed: Vec<String> = addresses
        .iter()
        .map(|address| match address {
            SocketAddr::V4(address) => address.ip().to_string(),
            SocketAddr::V6(address) => format!("[{}]", address.ip()),
        })
        .collect();
    Ok(Some(format!("{host}:{port}:{}", listed.join(","))))
}

fn null_device() -> &'static str {
    if cfg!(windows) { "NUL" } else { "/dev/null" }
}

fn config_entries(repo: &RemoteRepo) -> Vec<(String, String)> {
    let mut entries = vec![
        ("protocol.allow".to_string(), "never".to_string()),
        (format!("protocol.{}.allow", repo.url.scheme), "always".to_string()),
        ("credential.helper".to_string(), String::new()),
    ];
    if repo.url.is_ssh() {
        return entries;
    }
    entries.extend([
        ("http.followRedirects".to_string(), "false".to_string()),
        ("http.lowSpeedLimit".to_string(), "1000".to_string()),
        ("http.lowSpeedTime".to_string(), "60".to_string()),
    ]);
    if let Some(token) = &repo.token {
        let username = repo.username.as_deref().unwrap_or("git");
        let credentials = BASE64.encode(format!("{username}:{token}"));
        entries.push(("http.extraHeader".to_string(), format!("Authorization: Basic {credentials}")));
    }
    entries
}

enum Access {
    Local,
    Network { pinned: Option<String> },
    Ssh { ssh_command: String },
}

fn command(repo: &RemoteRepo, git_dir: Option<&Path>, access: Access) -> Command {
    let mut command = Command::new("git");
    if let Some(git_dir) = git_dir {
        command.arg("--git-dir").arg(git_dir);
    }
    let mut entries = config_entries(repo);
    let is_local = matches!(access, Access::Local);
    match access {
        Access::Network { pinned: Some(pinned) } => entries.push(("http.curloptResolve".to_string(), pinned)),
        Access::Ssh { ssh_command } => entries.push(("core.sshCommand".to_string(), ssh_command)),
        Access::Local | Access::Network { pinned: None } => {}
    }
    // The server's own SSH setup (agent, wrapper commands) must never take part in a sync.
    command
        .env_remove("GIT_DIR")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_SSH")
        .env_remove("GIT_SSH_COMMAND")
        .env_remove("SSH_AUTH_SOCK")
        .env("GIT_SSH_VARIANT", "ssh")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_LITERAL_PATHSPECS", "1")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", null_device())
        .env("GIT_CONFIG_COUNT", entries.len().to_string());
    if is_local {
        command.env("GIT_NO_LAZY_FETCH", "1");
    }
    for (index, (key, value)) in entries.into_iter().enumerate() {
        command.env(format!("GIT_CONFIG_KEY_{index}"), key).env(format!("GIT_CONFIG_VALUE_{index}"), value);
    }
    command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    command
}

fn git(repo: &RemoteRepo, git_dir: Option<&Path>) -> Command {
    command(repo, git_dir, Access::Local)
}

/// The returned session holds the key files and must live until the command has finished.
fn network_git(repo: &RemoteRepo, git_dir: Option<&Path>) -> Result<(Command, Option<SshSession>), ApiError> {
    if !repo.url.is_ssh() {
        return Ok((command(repo, git_dir, Access::Network { pinned: pinned_resolve(repo)? }), None));
    }
    let access = repo.ssh.as_ref().ok_or_else(|| {
        (StatusCode::CONFLICT, "This repository was linked with an SSH key that no longer exists. A project owner can switch the link to their own key in the link settings.".to_string())
    })?;
    let address = checked_addresses(&repo.url)?
        .first()
        .map(SocketAddr::ip)
        .ok_or_else(|| (StatusCode::BAD_GATEWAY, format!("Could not find the Git server {}", repo.url.host_name())))?;
    create_cache_root()?;
    let alias = ssh::host_alias(&repo.url);
    let session = SshSession::create(&cache_root(), access, alias)?;
    let ssh_command = ssh::ssh_command(&session.key_path(), &session.known_hosts_path(), alias, address);
    Ok((command(repo, git_dir, Access::Ssh { ssh_command }), Some(session)))
}

fn ssh_failure(mentions: impl Fn(&[&str]) -> bool, repo: &RemoteRepo) -> Option<ApiError> {
    if mentions(&["ssh: not found", "ssh: command not found"]) {
        return Some(ssh::not_installed());
    }
    if mentions(&["permission denied (publickey"]) {
        if repo.ssh.as_ref().is_some_and(|access| access.caller_is_key_user) {
            return Some((StatusCode::FORBIDDEN, "The Git server did not accept your TypstDrive SSH key. Add it to your account on the Git server; you find it in Settings, Git.".to_string()));
        }
        let key_user = repo.ssh.as_ref().map_or("the key user", |access| access.key_user_name.as_str());
        return Some((StatusCode::FORBIDDEN, format!("The Git server did not accept the TypstDrive SSH key of {key_user}. They can add it to the Git server from Settings, Git, or a project owner can switch the link to their own key in the link settings.")));
    }
    if mentions(&["host key verification failed", "remote host identification has changed"]) {
        return Some((StatusCode::CONFLICT, "The Git server's key changed since this repository was linked. Check the server key again in the link settings.".to_string()));
    }
    if mentions(&["connection refused", "connection timed out", "operation timed out", "no route to host", "network is unreachable"]) {
        return Some((StatusCode::BAD_GATEWAY, "Could not reach the Git server over SSH.".to_string()));
    }
    None
}

fn failure(stderr: &[u8], repo: &RemoteRepo) -> ApiError {
    let text = String::from_utf8_lossy(stderr);
    let lower = text.to_lowercase();
    let mentions = |needles: &[&str]| needles.iter().any(|needle| lower.contains(needle));
    let is_ssh = repo.url.is_ssh();
    if is_ssh {
        if let Some(error) = ssh_failure(mentions, repo) {
            return error;
        }
    }
    if !is_ssh && mentions(&["authentication failed", "could not read username", "could not read password", "403", "401", "access denied"]) {
        return (StatusCode::FORBIDDEN, "The Git server did not accept the access token. It needs read and write access to this repository.".to_string());
    }
    if mentions(&["non-fast-forward", "fetch first", "[rejected]"]) {
        return (StatusCode::CONFLICT, "The repository has new commits. Pull them first.".to_string());
    }
    if mentions(&["couldn't find remote ref", "not found", "does not appear to be a git repository"]) {
        let hint = if is_ssh { "The SSH key needs access to it." } else { "Private repositories need an access token." };
        return (StatusCode::NOT_FOUND, format!("The Git server could not find the repository or branch. {hint}"));
    }
    // ssh names the key file in some errors; that path must not reach the browser.
    let session_dir = cache_root().join(ssh::SESSION_PREFIX).display().to_string();
    let last_line = text
        .lines()
        .rev()
        .find(|line| !line.trim().is_empty() && !line.contains(&session_dir))
        .unwrap_or("unknown error");
    (StatusCode::BAD_GATEWAY, format!("Git failed: {}", last_line.trim()))
}

fn spawn_error(error: std::io::Error) -> ApiError {
    match error.kind() {
        ErrorKind::NotFound => (StatusCode::INTERNAL_SERVER_ERROR, "Git is not installed on this server".to_string()),
        _ => crate::server_errors::hidden(error),
    }
}

fn run(repo: &RemoteRepo, mut command: Command) -> Result<String, ApiError> {
    let output = command.output().map_err(spawn_error)?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        Err(failure(&output.stderr, repo))
    }
}

fn run_with_input(repo: &RemoteRepo, mut command: Command, input: &[u8]) -> Result<String, ApiError> {
    let mut child = command.stdin(Stdio::piped()).spawn().map_err(spawn_error)?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(input).map_err(crate::server_errors::hidden)?;
    }
    let output = child.wait_with_output().map_err(spawn_error)?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        Err(failure(&output.stderr, repo))
    }
}

fn branch_ref(repo: &RemoteRepo) -> String {
    format!("refs/heads/{}", repo.branch)
}

fn fetch(repo: &RemoteRepo) -> Result<PathBuf, ApiError> {
    let dir = repo_dir(repo);
    if dir.join("HEAD").exists() {
        let mut set_url = git(repo, Some(&dir));
        set_url.args(["remote", "set-url", "origin", repo.url.text.as_str()]);
        run(repo, set_url)?;
        let (mut fetch, _session) = network_git(repo, Some(&dir))?;
        fetch.args(["fetch", "--depth=1", "--filter=blob:none", "--no-tags", "--update-head-ok", "origin"]);
        fetch.arg(format!("+{0}:{0}", branch_ref(repo)));
        run(repo, fetch)?;
        return Ok(dir);
    }

    let _ = std::fs::remove_dir_all(&dir);
    create_cache_root()?;
    let (mut clone, _session) = network_git(repo, None)?;
    clone.args(["clone", "--bare", "--depth=1", "--filter=blob:none", "--single-branch", "--no-tags", "--branch", repo.branch.as_str(), "--", repo.url.text.as_str()]);
    clone.arg(&dir);
    if let Err(error) = run(repo, clone) {
        let _ = std::fs::remove_dir_all(&dir);
        return Err(error);
    }
    Ok(dir)
}

fn has_commit(repo: &RemoteRepo, dir: &Path, commit: &str) -> bool {
    let mut check = git(repo, Some(dir));
    check.args(["cat-file", "-e", format!("{commit}^{{commit}}").as_str()]);
    dir.join("HEAD").exists() && run(repo, check).is_ok()
}

fn dir_with_commit(repo: &RemoteRepo, commit: &str) -> Result<PathBuf, ApiError> {
    let dir = repo_dir(repo);
    if has_commit(repo, &dir, commit) {
        return Ok(dir);
    }
    let dir = fetch(repo)?;
    if has_commit(repo, &dir, commit) {
        Ok(dir)
    } else {
        Err((StatusCode::CONFLICT, "The repository has changed since the last sync. Pull the latest changes first.".to_string()))
    }
}

pub fn head(repo: &RemoteRepo) -> Result<String, ApiError> {
    let dir = fetch(repo)?;
    let mut parse = git(repo, Some(&dir));
    parse.args(["rev-parse", "--verify", format!("{}^{{commit}}", branch_ref(repo)).as_str()]);
    run(repo, parse)
}

pub fn list_files(repo: &RemoteRepo, commit: &str) -> Result<Vec<RemoteEntry>, ApiError> {
    let dir = dir_with_commit(repo, commit)?;
    let mut list = git(repo, Some(&dir));
    list.args(["ls-tree", "-r", "-z", commit]);
    if !repo.folder.is_empty() {
        list.args(["--", format!("{}/", repo.folder).as_str()]);
    }
    let output = run(repo, list)?;
    Ok(output
        .split('\0')
        .filter_map(|line| {
            let (header, full_path) = line.split_once('\t')?;
            let mut fields = header.split(' ');
            let (mode, kind, sha) = (fields.next()?, fields.next()?, fields.next()?);
            (kind == "blob" && mode != SYMLINK_MODE).then_some(())?;
            Some(RemoteEntry { path: repo.relative_path(full_path)?, sha: sha.to_string(), size: None })
        })
        .collect())
}

pub fn prefetch(repo: &RemoteRepo, shas: &[String]) -> Result<(), ApiError> {
    let dir = repo_dir(repo);
    if !dir.join("HEAD").exists() {
        return Ok(());
    }
    for batch in shas.chunks(PREFETCH_BATCH) {
        let (mut fetch, _session) = network_git(repo, Some(&dir))?;
        fetch.args(["-c", "fetch.negotiationAlgorithm=noop", "fetch", "origin", "--no-tags", "--no-write-fetch-head", "--recurse-submodules=no", "--filter=blob:none", "--stdin"]);
        run_with_input(repo, fetch, batch.join("\n").as_bytes())?;
    }
    Ok(())
}

pub fn read_blob(repo: &RemoteRepo, sha: &str) -> Result<Option<Vec<u8>>, ApiError> {
    let (mut read, _session) = network_git(repo, Some(&repo_dir(repo)))?;
    read.args(["cat-file", "blob", sha]);
    let mut child = read.spawn().map_err(spawn_error)?;
    let mut bytes = Vec::new();
    if let Some(stdout) = child.stdout.take() {
        stdout
            .take(MAX_FILE_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(crate::server_errors::hidden)?;
    }
    if bytes.len() as u64 > MAX_FILE_BYTES {
        let _ = child.kill();
        let _ = child.wait();
        return Ok(None);
    }
    let output = child.wait_with_output().map_err(spawn_error)?;
    if output.status.success() {
        Ok(Some(bytes))
    } else {
        Err(failure(&output.stderr, repo))
    }
}

fn index_line(repo: &RemoteRepo, dir: &Path, change: &FileChange) -> Result<String, ApiError> {
    let path = repo.full_path(&change.path);
    if change.kind == ChangeKind::Deleted {
        return Ok(format!("{REMOVED_ENTRY}\t{path}\n"));
    }
    let mut hash = git(repo, Some(dir));
    hash.args(["hash-object", "-w", "--stdin"]);
    let sha = run_with_input(repo, hash, &change.content)?;
    Ok(format!("{FILE_MODE} {sha}\t{path}\n"))
}

fn author_command(repo: &RemoteRepo, dir: &Path, author: &Author) -> Command {
    let mut command = git(repo, Some(dir));
    command
        .env("GIT_AUTHOR_NAME", &author.name)
        .env("GIT_AUTHOR_EMAIL", &author.email)
        .env("GIT_COMMITTER_NAME", &author.name)
        .env("GIT_COMMITTER_EMAIL", &author.email);
    command
}

fn write_commit_tree(repo: &RemoteRepo, dir: &Path, index: &Path, base_commit: &str, changes: &[FileChange]) -> Result<String, ApiError> {
    let mut read_tree = git(repo, Some(dir));
    read_tree.env("GIT_INDEX_FILE", index).args(["read-tree", base_commit]);
    run(repo, read_tree)?;

    let lines = changes.iter().map(|change| index_line(repo, dir, change)).collect::<Result<Vec<String>, ApiError>>()?;
    let mut update_index = git(repo, Some(dir));
    update_index.env("GIT_INDEX_FILE", index).args(["update-index", "--index-info"]);
    run_with_input(repo, update_index, lines.concat().as_bytes())?;

    let mut write_tree = git(repo, Some(dir));
    write_tree.env("GIT_INDEX_FILE", index).args(["write-tree", "--missing-ok"]);
    run(repo, write_tree)
}

pub fn commit(repo: &RemoteRepo, base_commit: &str, changes: &[FileChange], message: &str, author: &Author) -> Result<String, ApiError> {
    let dir = dir_with_commit(repo, base_commit)?;
    let index = dir.join(INDEX_FILE_NAME);
    let _ = std::fs::remove_file(&index);
    let tree = write_commit_tree(repo, &dir, &index, base_commit, changes);
    let _ = std::fs::remove_file(&index);
    let tree = tree?;

    let mut commit_tree = author_command(repo, &dir, author);
    commit_tree.args(["commit-tree", tree.as_str(), "-p", base_commit, "-F", "-"]);
    let commit = run_with_input(repo, commit_tree, message.as_bytes())?;

    let (mut push, _session) = network_git(repo, Some(&dir))?;
    push.args(["push", "origin", format!("{commit}:{}", branch_ref(repo)).as_str()]);
    run(repo, push)?;

    let mut update_ref = git(repo, Some(&dir));
    update_ref.args(["update-ref", branch_ref(repo).as_str(), commit.as_str()]);
    run(repo, update_ref)?;
    Ok(commit)
}

#[cfg(test)]
mod tests {
    use super::super::{Provider, SshAccess};
    use super::*;
    use crate::git::repo_settings::RepoUrl;

    fn ssh_repo() -> RemoteRepo {
        RemoteRepo {
            provider: Provider::Ssh,
            url: RepoUrl::parse_any("git@example.com:owner/repo.git").unwrap(),
            branch: "main".to_string(),
            folder: String::new(),
            username: None,
            token: None,
            cache_name: "test".to_string(),
            ssh: Some(SshAccess { private_key: "KEY\n".into(), host_key: "ssh-ed25519 AAAA".into(), key_user_name: "alice".into(), caller_is_key_user: false }),
        }
    }

    #[test]
    fn removes_leftover_key_folders_only() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir(root.path().join("ssh-x")).unwrap();
        std::fs::write(root.path().join("ssh-x").join("key"), "KEY\n").unwrap();
        std::fs::create_dir(root.path().join("project-y")).unwrap();
        remove_ssh_sessions(root.path());
        assert!(!root.path().join("ssh-x").exists());
        assert!(root.path().join("project-y").exists());
        remove_ssh_sessions(&root.path().join("missing"));
    }

    #[test]
    fn maps_host_key_failures() {
        let (status, message) = failure(b"Host key verification failed.\nfatal: Could not read from remote repository.", &ssh_repo());
        assert_eq!(status, StatusCode::CONFLICT);
        assert!(message.contains("key changed"));
    }

    #[test]
    fn maps_rejected_ssh_keys() {
        let stderr = b"git@example.com: Permission denied (publickey).";
        let (status, message) = failure(stderr, &ssh_repo());
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert!(message.contains("alice") && message.contains("switch the link to their own key") && !message.contains("access token"));

        let mut own = ssh_repo();
        own.ssh.as_mut().unwrap().caller_is_key_user = true;
        let (status, message) = failure(stderr, &own);
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(message, "The Git server did not accept your TypstDrive SSH key. Add it to your account on the Git server; you find it in Settings, Git.");
    }

    #[test]
    fn ssh_repos_send_no_http_credentials() {
        let entries = config_entries(&ssh_repo());
        assert!(entries.iter().any(|(key, value)| key == "protocol.ssh.allow" && value == "always"));
        assert!(entries.iter().all(|(key, _)| !key.starts_with("http.")));
    }

    #[test]
    fn keeps_key_paths_out_of_messages() {
        let key = cache_root().join("ssh-abc123").join("key");
        let stderr = format!("Load key \"{}\": invalid format\n", key.display());
        let (status, message) = failure(stderr.as_bytes(), &ssh_repo());
        assert_eq!(status, StatusCode::BAD_GATEWAY);
        assert!(!message.contains("ssh-abc123"), "{message}");
        let (status, message) = failure(b"sh: 1: ssh: not found\nfatal: Could not read from remote repository.", &ssh_repo());
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert!(message.contains("SSH is not installed"));
    }
}
