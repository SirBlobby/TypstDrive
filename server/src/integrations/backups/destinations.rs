use std::time::Duration;

use futures_util::StreamExt;
use object_store::aws::AmazonS3Builder;
use object_store::path::Path as ObjectPath;
use object_store::{ObjectStore, PutPayload};
use serde::{Deserialize, Serialize};

pub const FILE_PREFIX: &str = "typserif-backup-";
const WEBDAV_TIMEOUT: Duration = Duration::from_secs(300);

#[derive(Serialize, Deserialize, Clone)]
pub struct S3Location {
    pub endpoint: String,
    pub bucket: String,
    pub region: String,
    pub prefix: String,
}

pub struct Credentials {
    pub username: String,
    pub secret: String,
}

fn host_and_port(url: &str) -> Result<String, String> {
    let without_scheme = url.split_once("://").map(|(_, rest)| rest).ok_or("The address must start with https://")?;
    let authority = without_scheme.split('/').next().unwrap_or_default();
    let authority = authority.rsplit_once('@').map(|(_, host)| host).unwrap_or(authority);
    if authority.is_empty() {
        return Err("The address has no server name".to_string());
    }
    let default_port = if url.starts_with("https://") { 443 } else { 80 };
    let has_port = authority.rsplit_once(':').is_some_and(|(_, port)| port.chars().all(|character| character.is_ascii_digit()));
    Ok(if has_port { authority.to_string() } else { format!("{authority}:{default_port}") })
}

pub fn check_public(url: &str) -> Result<(), String> {
    crate::security::remote_hosts::resolve_remote_host(&host_and_port(url)?).map(|_| ()).map_err(|error| error.to_string())
}

fn s3_store(location: &S3Location, credentials: &Credentials) -> Result<impl ObjectStore, String> {
    check_public(&location.endpoint)?;
    AmazonS3Builder::new()
        .with_endpoint(location.endpoint.trim_end_matches('/'))
        .with_allow_http(location.endpoint.starts_with("http://"))
        .with_bucket_name(&location.bucket)
        .with_region(if location.region.is_empty() { "us-east-1" } else { &location.region })
        .with_access_key_id(&credentials.username)
        .with_secret_access_key(&credentials.secret)
        .build()
        .map_err(|error| error.to_string())
}

fn s3_key(location: &S3Location, file_name: &str) -> String {
    let prefix = location.prefix.trim_matches('/');
    if prefix.is_empty() { file_name.to_string() } else { format!("{prefix}/{file_name}") }
}

pub async fn upload_s3(location: &S3Location, credentials: &Credentials, file_name: &str, data: Vec<u8>, keep: usize) -> Result<(), String> {
    let store = s3_store(location, credentials)?;
    store
        .put(&ObjectPath::from(s3_key(location, file_name)), PutPayload::from(data))
        .await
        .map_err(|error| error.to_string())?;
    let prefix = ObjectPath::from(location.prefix.trim_matches('/'));
    let listing_prefix = if location.prefix.trim_matches('/').is_empty() { None } else { Some(&prefix) };
    let mut names: Vec<ObjectPath> = store
        .list(listing_prefix)
        .filter_map(|entry| async move { entry.ok().map(|meta| meta.location) })
        .filter(|path| {
            let keep_entry = path.filename().is_some_and(|name| name.starts_with(FILE_PREFIX) && name.ends_with(".zip"));
            async move { keep_entry }
        })
        .collect()
        .await;
    names.sort_by_key(|path| path.to_string());
    let surplus = names.len().saturating_sub(keep);
    for path in names.into_iter().take(surplus) {
        let _ = store.delete(&path).await;
    }
    Ok(())
}

fn webdav_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout(WEBDAV_TIMEOUT)
        .redirects(0)
        .user_agent("Typserif-Backups")
        .resolver(crate::security::remote_hosts::resolve_remote_host)
        .build()
}

fn folder_url(url: &str) -> String {
    if url.ends_with('/') { url.to_string() } else { format!("{url}/") }
}

fn basic_auth(credentials: &Credentials) -> String {
    use base64::Engine as _;
    format!("Basic {}", base64::engine::general_purpose::STANDARD.encode(format!("{}:{}", credentials.username, credentials.secret)))
}

fn webdav_listing(agent: &ureq::Agent, folder: &str, authorization: &str) -> Vec<String> {
    let Ok(response) = agent.request("PROPFIND", folder).set("Authorization", authorization).set("Depth", "1").call() else {
        return Vec::new();
    };
    let body = response.into_string().unwrap_or_default();
    let mut names = Vec::new();
    for part in body.split("href>").skip(1) {
        let href = part.split('<').next().unwrap_or_default();
        if let Some(name) = href.trim_end_matches('/').rsplit('/').next() {
            if name.starts_with(FILE_PREFIX) && name.ends_with(".zip") && !names.contains(&name.to_string()) {
                names.push(name.to_string());
            }
        }
    }
    names
}

pub async fn upload_webdav(url: &str, credentials: &Credentials, file_name: &str, data: Vec<u8>, keep: usize) -> Result<(), String> {
    check_public(url)?;
    let folder = folder_url(url);
    let authorization = basic_auth(credentials);
    let file_name = file_name.to_string();
    tokio::task::spawn_blocking(move || {
        let agent = webdav_agent();
        agent
            .put(&format!("{folder}{file_name}"))
            .set("Authorization", &authorization)
            .set("Content-Type", "application/zip")
            .send_bytes(&data)
            .map_err(|error| error.to_string())?;
        let mut names = webdav_listing(&agent, &folder, &authorization);
        names.sort();
        let surplus = names.len().saturating_sub(keep);
        for name in names.into_iter().take(surplus) {
            let _ = agent.delete(&format!("{folder}{name}")).set("Authorization", &authorization).call();
        }
        Ok(())
    })
    .await
    .map_err(|error| error.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_host_to_check() {
        assert_eq!(host_and_port("https://cloud.example.com/remote.php/dav").unwrap(), "cloud.example.com:443");
        assert_eq!(host_and_port("http://user@10.0.0.1:8080/x").unwrap(), "10.0.0.1:8080");
        assert!(host_and_port("cloud.example.com").is_err());
    }
}
