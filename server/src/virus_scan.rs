use std::sync::OnceLock;
use std::time::Duration;

use axum::http::StatusCode;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

type ApiError = (StatusCode, String);

const CHUNK_BYTES: usize = 64 * 1024;
const SCAN_TIMEOUT: Duration = Duration::from_secs(60);
const MAX_REPLY_BYTES: usize = 4096;

struct ScannerConfig {
    address: String,
    allow_when_unavailable: bool,
}

enum Verdict {
    Clean,
    Infected(String),
    Unavailable(String),
}

fn config() -> Option<&'static ScannerConfig> {
    static CONFIG: OnceLock<Option<ScannerConfig>> = OnceLock::new();
    CONFIG
        .get_or_init(|| {
            let address = std::env::var("CLAMAV_ADDRESS").ok().map(|value| value.trim().to_string()).filter(|value| !value.is_empty())?;
            let allow_when_unavailable = std::env::var("CLAMAV_ALLOW_WHEN_UNAVAILABLE")
                .is_ok_and(|value| value.trim().eq_ignore_ascii_case("true") || value.trim() == "1");
            tracing::info!("Uploads are scanned for viruses with ClamAV at {address}");
            Some(ScannerConfig { address, allow_when_unavailable })
        })
        .as_ref()
}

async fn ask_clamd(address: &str, data: &[u8]) -> std::io::Result<String> {
    let mut stream = TcpStream::connect(address).await?;
    stream.write_all(b"zINSTREAM\0").await?;
    for chunk in data.chunks(CHUNK_BYTES) {
        stream.write_all(&(chunk.len() as u32).to_be_bytes()).await?;
        stream.write_all(chunk).await?;
    }
    stream.write_all(&0u32.to_be_bytes()).await?;
    stream.flush().await?;

    let mut reply = Vec::new();
    let mut buffer = [0u8; 512];
    loop {
        let read = stream.read(&mut buffer).await?;
        if read == 0 {
            break;
        }
        reply.extend_from_slice(&buffer[..read]);
        if reply.contains(&0) || reply.len() > MAX_REPLY_BYTES {
            break;
        }
    }
    let end = reply.iter().position(|byte| *byte == 0).unwrap_or(reply.len());
    Ok(String::from_utf8_lossy(&reply[..end]).trim().to_string())
}

fn read_verdict(reply: &str) -> Verdict {
    let answer = reply.strip_prefix("stream:").unwrap_or(reply).trim();
    if answer == "OK" {
        return Verdict::Clean;
    }
    if let Some(name) = answer.strip_suffix("FOUND") {
        return Verdict::Infected(name.trim().to_string());
    }
    Verdict::Unavailable(answer.to_string())
}

async fn scan(config: &ScannerConfig, data: &[u8]) -> Verdict {
    match tokio::time::timeout(SCAN_TIMEOUT, ask_clamd(&config.address, data)).await {
        Ok(Ok(reply)) => read_verdict(&reply),
        Ok(Err(error)) => Verdict::Unavailable(error.to_string()),
        Err(_) => Verdict::Unavailable("the scan took too long".to_string()),
    }
}

pub async fn check(data: &[u8], file_name: &str) -> Result<(), ApiError> {
    let Some(config) = config() else {
        return Ok(());
    };
    match scan(config, data).await {
        Verdict::Clean => Ok(()),
        Verdict::Infected(name) => {
            tracing::warn!("Refused upload {file_name}: ClamAV found {name}");
            Err((StatusCode::UNPROCESSABLE_ENTITY, format!("{file_name} was refused because the virus scanner found {name} in it.")))
        }
        Verdict::Unavailable(reason) => {
            tracing::warn!("ClamAV could not scan {file_name}: {reason}");
            if config.allow_when_unavailable {
                Ok(())
            } else {
                Err((StatusCode::SERVICE_UNAVAILABLE, "Uploads are paused because the virus scanner is not available. Try again later.".to_string()))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_clean_and_infected_replies() {
        assert!(matches!(read_verdict("stream: OK"), Verdict::Clean));
        assert!(matches!(read_verdict("stream: Eicar-Test-Signature FOUND"), Verdict::Infected(name) if name == "Eicar-Test-Signature"));
        assert!(matches!(read_verdict("INSTREAM size limit exceeded. ERROR"), Verdict::Unavailable(_)));
    }
}
