use std::fs::OpenOptions;
use std::io::{ErrorKind, Write};
use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use axum::http::StatusCode;
use ssh_key::{HashAlg, PublicKey};

use super::SshAccess;
use crate::git::repo_settings::RepoUrl;
use crate::git::ApiError;

const HOST_KEY_TYPES: [&str; 5] = ["ssh-ed25519", "ecdsa-sha2-nistp256", "ecdsa-sha2-nistp384", "ecdsa-sha2-nistp521", "ssh-rsa"];
const KEY_FILE_NAME: &str = "key";
const KNOWN_HOSTS_FILE_NAME: &str = "known_hosts";
pub const SESSION_PREFIX: &str = "ssh-";

pub fn not_installed() -> ApiError {
    (StatusCode::INTERNAL_SERVER_ERROR, "SSH is not installed on this server".to_string())
}

/// Holds the private key and pinned host key for one `git` command; dropping it deletes both.
pub struct SshSession {
    dir: tempfile::TempDir,
}

impl SshSession {
    pub fn create(root: &Path, access: &SshAccess, alias: &str) -> Result<SshSession, ApiError> {
        // Both lines end up in a known_hosts file, so a stray space or newline could add a trusted key or host.
        if !is_host_key_line(&access.host_key) || !is_safe_alias(alias) {
            return Err((StatusCode::CONFLICT, "Check the Git server's key before linking.".to_string()));
        }
        let dir = tempfile::Builder::new().prefix(SESSION_PREFIX).tempdir_in(root).map_err(crate::server_errors::hidden)?;
        // ssh expands `%`, `~` and splits on spaces inside these paths, so only plain paths are accepted.
        if !is_plain_path(dir.path()) {
            return Err((StatusCode::INTERNAL_SERVER_ERROR, "The Git cache folder needs a path without spaces or special characters to use SSH".to_string()));
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o700)).map_err(crate::server_errors::hidden)?;
        }
        let session = SshSession { dir };
        let mut private_key = access.private_key.clone();
        if !private_key.ends_with('\n') {
            private_key.push('\n');
        }
        write_private(&session.key_path(), private_key.as_bytes())?;
        write_private(&session.known_hosts_path(), format!("{alias} {}\n", access.host_key).as_bytes())?;
        Ok(session)
    }

    pub fn key_path(&self) -> PathBuf {
        self.dir.path().join(KEY_FILE_NAME)
    }

    pub fn known_hosts_path(&self) -> PathBuf {
        self.dir.path().join(KNOWN_HOSTS_FILE_NAME)
    }
}

fn write_private(path: &Path, contents: &[u8]) -> Result<(), ApiError> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path).map_err(crate::server_errors::hidden)?;
    file.write_all(contents).map_err(crate::server_errors::hidden)
}

fn is_plain_path(path: &Path) -> bool {
    path.to_str()
        .is_some_and(|text| text.chars().all(|character| character.is_ascii_alphanumeric() || matches!(character, '/' | '.' | '_' | '-')))
}

fn is_safe_alias(alias: &str) -> bool {
    alias.starts_with(|character: char| character.is_ascii_alphanumeric() || character == ':')
        && alias.chars().all(|character| character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | ':'))
}

pub fn is_host_key_line(line: &str) -> bool {
    match line.split_once(' ') {
        Some((kind, data)) => {
            HOST_KEY_TYPES.contains(&kind) && !data.is_empty() && data.chars().all(|character| character.is_ascii_alphanumeric() || matches!(character, '+' | '/' | '='))
        }
        None => false,
    }
}

/// The name the pinned host key is stored under; brackets around an IPv6 address are dropped.
pub fn host_alias(url: &RepoUrl) -> &str {
    let host = url.host_name();
    host.strip_prefix('[').and_then(|inner| inner.strip_suffix(']')).unwrap_or(host)
}

pub fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', r"'\''"))
}

/// Git runs this through the shell, so every value is quoted.
pub fn ssh_command(key: &Path, known_hosts: &Path, alias: &str, address: IpAddr) -> String {
    let options = [
        "IdentitiesOnly=yes".to_string(),
        "IdentityAgent=none".to_string(),
        "BatchMode=yes".to_string(),
        "PasswordAuthentication=no".to_string(),
        "KbdInteractiveAuthentication=no".to_string(),
        "StrictHostKeyChecking=yes".to_string(),
        format!("UserKnownHostsFile={}", known_hosts.display()),
        "GlobalKnownHostsFile=/dev/null".to_string(),
        "UpdateHostKeys=no".to_string(),
        format!("HostKeyAlias={alias}"),
        format!("HostName={address}"),
        "ProxyCommand=none".to_string(),
        "ProxyJump=none".to_string(),
        "ControlMaster=no".to_string(),
        "ForwardAgent=no".to_string(),
        "ClearAllForwardings=yes".to_string(),
        "ConnectTimeout=15".to_string(),
        "ServerAliveInterval=15".to_string(),
        "ServerAliveCountMax=4".to_string(),
        "LogLevel=ERROR".to_string(),
    ];
    let mut command = format!("ssh -F {} -i {}", shell_quote("/dev/null"), shell_quote(&key.display().to_string()));
    for option in options {
        command.push_str(" -o ");
        command.push_str(&shell_quote(&option));
    }
    command
}

pub fn pick_host_key(keyscan_output: &str) -> Option<String> {
    let keys: Vec<String> = keyscan_output
        .lines()
        .map(str::trim)
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| {
            let mut fields = line.split_whitespace();
            let (_host, kind, data) = (fields.next()?, fields.next()?, fields.next()?);
            Some(format!("{kind} {data}"))
        })
        .filter(|line| is_host_key_line(line))
        .collect();
    HOST_KEY_TYPES
        .iter()
        .find_map(|kind| keys.iter().find(|line| line.split_once(' ').is_some_and(|(found, _)| found == *kind)))
        .cloned()
}

pub fn host_key_fingerprint(host_key: &str) -> Option<String> {
    let key = PublicKey::from_openssh(host_key).ok()?;
    let algorithm = key.algorithm();
    let name = algorithm.as_str();
    let label = if name.starts_with("ecdsa-") { "ECDSA".to_string() } else { name.strip_prefix("ssh-").unwrap_or(name).to_ascii_uppercase() };
    Some(format!("{label} {}", key.fingerprint(HashAlg::Sha256)))
}

pub fn keyscan(address: SocketAddr) -> Result<String, ApiError> {
    let output = Command::new("ssh-keyscan")
        .args(["-T", "10", "-t", "ed25519,ecdsa,rsa", "-p"])
        .arg(address.port().to_string())
        .arg(address.ip().to_string())
        .stdin(Stdio::null())
        .output()
        .map_err(|error| match error.kind() {
            ErrorKind::NotFound => not_installed(),
            _ => crate::server_errors::hidden(error),
        })?;
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_every_value_in_ssh_command() {
        let command = ssh_command(Path::new("/c/ssh-x/key"), Path::new("/c/ssh-x/known_hosts"), "git.example.com", "203.0.113.7".parse().unwrap());
        for option in ["-F '/dev/null'", "-i '/c/ssh-x/key'", "IdentitiesOnly=yes", "IdentityAgent=none", "BatchMode=yes",
            "StrictHostKeyChecking=yes", "UserKnownHostsFile=/c/ssh-x/known_hosts", "GlobalKnownHostsFile=/dev/null",
            "HostKeyAlias=git.example.com", "HostName=203.0.113.7", "ProxyCommand=none", "ProxyJump=none",
            "ControlMaster=no", "ForwardAgent=no", "ClearAllForwardings=yes", "UpdateHostKeys=no", "PasswordAuthentication=no",
            "KbdInteractiveAuthentication=no", "ConnectTimeout=15"] {
            assert!(command.contains(option), "{option} missing from {command}");
        }
        assert_eq!(shell_quote("a'b"), r"'a'\''b'");
        assert!(command.split(" -o ").skip(1).all(|part| part.starts_with('\'') && part.trim_end().ends_with('\'')));
    }

    #[test]
    fn removes_key_directory_on_drop() {
        let root = tempfile::tempdir().unwrap();
        let access = SshAccess { private_key: "KEY\n".into(), host_key: "ssh-ed25519 AAAA".into(), key_user_name: "alice".into(), caller_is_key_user: false };
        let session = SshSession::create(root.path(), &access, "git.example.com").unwrap();
        let dir = session.key_path().parent().unwrap().to_path_buf();
        assert_eq!(std::fs::read_to_string(session.known_hosts_path()).unwrap(), "git.example.com ssh-ed25519 AAAA\n");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(&dir).unwrap().permissions().mode() & 0o777, 0o700);
            assert_eq!(std::fs::metadata(session.key_path()).unwrap().permissions().mode() & 0o777, 0o600);
        }
        drop(session);
        assert!(!dir.exists());
    }

    #[test]
    fn picks_the_strongest_host_key() {
        let output = "# host:22 SSH-2.0\nhost ssh-rsa RSAKEY\nhost ecdsa-sha2-nistp256 ECKEY\nhost ssh-ed25519 EDKEY\n";
        assert_eq!(pick_host_key(output).as_deref(), Some("ssh-ed25519 EDKEY"));
        assert_eq!(pick_host_key("host ssh-rsa RSAKEY\n").as_deref(), Some("ssh-rsa RSAKEY"));
        assert_eq!(pick_host_key("# nothing\n"), None);
    }

    #[test]
    fn labels_host_key_fingerprints() {
        let key = crate::git::ssh_keys::generate("x").unwrap();
        let host_key = key.public_key.rsplit_once(' ').unwrap().0;
        assert_eq!(host_key_fingerprint(host_key), Some(format!("ED25519 {}", key.fingerprint)));
        assert_eq!(host_key_fingerprint("ssh-ed25519 not-base64"), None);
        let ecdsa = "ecdsa-sha2-nistp256 AAAAE2VjZHNhLXNoYTItbmlzdHAyNTYAAAAIbmlzdHAyNTYAAABBBEmKSENjQEezOmxkZMy7opKgwFB9nkt5YRrYMjNuG5N87uRgg6CLrbo5wAdT/y6v0mKV0U2w0WZ2YB/++Tpockg=";
        assert_eq!(host_key_fingerprint(ecdsa).as_deref(), Some("ECDSA SHA256:p2QAMXNIC1TJYWeIOttrVc98/R1BUFWu3/LiyKgUfQM"));
        use base64::{engine::general_purpose::STANDARD, Engine as _};
        let field = |bytes: &[u8]| [(bytes.len() as u32).to_be_bytes().as_slice(), bytes].concat();
        let modulus = [[0u8].as_slice(), &[0xc5; 256]].concat();
        let rsa = format!("ssh-rsa {}", STANDARD.encode([field(b"ssh-rsa"), field(&[1, 0, 1]), field(&modulus)].concat()));
        assert!(host_key_fingerprint(&rsa).is_some_and(|label| label.starts_with("RSA SHA256:")));
    }
}
