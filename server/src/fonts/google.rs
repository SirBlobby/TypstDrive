use std::io::Read;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use axum::http::StatusCode;
use serde::Serialize;
use serde_json::Value;

use super::intake::read_font;
use super::library::NewFont;
use super::ApiError;

const CATALOG_URL: &str = "https://fonts.google.com/metadata/fonts";
const STYLESHEET_URL: &str = "https://fonts.googleapis.com/css2";
const FONT_FILE_PREFIX: &str = "https://fonts.gstatic.com/";
const SAFETY_PREFIX: &str = ")]}'";
const CATALOG_LIFETIME: Duration = Duration::from_secs(24 * 60 * 60);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
const MAX_FONT_FILE_BYTES: u64 = 30 * 1024 * 1024;
const MAX_CATALOG_BYTES: u64 = 50 * 1024 * 1024;
const MAX_RESULTS: usize = 40;

#[derive(Clone, Serialize)]
pub struct GoogleFamily {
    pub family: String,
    pub category: String,
    pub styles: Vec<String>,
    #[serde(skip)]
    popularity: i64,
}

struct CachedCatalog {
    loaded_at: Instant,
    families: Arc<Vec<GoogleFamily>>,
}

fn catalog_cache() -> &'static Mutex<Option<CachedCatalog>> {
    static CATALOG: OnceLock<Mutex<Option<CachedCatalog>>> = OnceLock::new();
    CATALOG.get_or_init(|| Mutex::new(None))
}

fn unreachable_error() -> ApiError {
    (StatusCode::BAD_GATEWAY, "Could not reach Google Fonts. Try again later, or upload the font files instead.".to_string())
}

fn unreadable_error() -> ApiError {
    (StatusCode::BAD_GATEWAY, "Google Fonts sent an answer this server does not understand. Upload the font files instead.".to_string())
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout(REQUEST_TIMEOUT)
        .redirects(3)
        .resolver(crate::security::remote_hosts::resolve_remote_host)
        .build()
}

fn read_limited(response: ureq::Response, limit: u64) -> Result<Vec<u8>, ApiError> {
    let mut bytes = Vec::new();
    response.into_reader().take(limit + 1).read_to_end(&mut bytes).map_err(|_| unreachable_error())?;
    if bytes.len() as u64 > limit {
        return Err((StatusCode::PAYLOAD_TOO_LARGE, "A Google font file is larger than this server allows".to_string()));
    }
    Ok(bytes)
}

fn get_bytes(url: &str, limit: u64) -> Result<Vec<u8>, ApiError> {
    let response = agent().get(url).call().map_err(|_| unreachable_error())?;
    read_limited(response, limit)
}

pub fn parse_catalog(body: &str) -> Result<Vec<GoogleFamily>, ApiError> {
    let json = body.trim_start().strip_prefix(SAFETY_PREFIX).unwrap_or(body);
    let value: Value = serde_json::from_str(json).map_err(|_| unreadable_error())?;
    let list = value.get("familyMetadataList").and_then(Value::as_array).ok_or_else(unreadable_error)?;
    Ok(list
        .iter()
        .filter_map(|entry| {
            let family = entry.get("family")?.as_str()?.to_string();
            let styles: Vec<String> = entry.get("fonts")?.as_object()?.keys().cloned().collect();
            Some(GoogleFamily {
                family,
                category: entry.get("category").and_then(Value::as_str).unwrap_or_default().to_string(),
                styles,
                popularity: entry.get("popularity").and_then(Value::as_i64).unwrap_or(i64::MAX),
            })
        })
        .collect())
}

async fn catalog() -> Result<Arc<Vec<GoogleFamily>>, ApiError> {
    if let Ok(cached) = catalog_cache().lock() {
        if let Some(catalog) = cached.as_ref().filter(|catalog| catalog.loaded_at.elapsed() < CATALOG_LIFETIME) {
            return Ok(catalog.families.clone());
        }
    }
    let families = tokio::task::spawn_blocking(|| {
        let bytes = get_bytes(CATALOG_URL, MAX_CATALOG_BYTES)?;
        parse_catalog(&String::from_utf8_lossy(&bytes))
    })
    .await
    .map_err(crate::http::server_errors::hidden)??;
    let families = Arc::new(families);
    if let Ok(mut cached) = catalog_cache().lock() {
        *cached = Some(CachedCatalog { loaded_at: Instant::now(), families: families.clone() });
    }
    Ok(families)
}

pub fn search_catalog(families: &[GoogleFamily], query: &str) -> Vec<GoogleFamily> {
    let query = query.trim().to_lowercase();
    let mut found: Vec<(usize, &GoogleFamily)> = families
        .iter()
        .filter_map(|family| family.family.to_lowercase().find(&query).map(|position| (position, family)))
        .collect();
    found.sort_by_key(|(position, family)| (*position != 0, family.popularity));
    found.into_iter().take(MAX_RESULTS).map(|(_, family)| family.clone()).collect()
}

pub async fn search(query: &str) -> Result<Vec<GoogleFamily>, ApiError> {
    Ok(search_catalog(&catalog().await?, query))
}

fn style_axis(style: &str) -> Option<(u8, u16)> {
    let (weight, italic) = match style.strip_suffix('i') {
        Some(weight) => (weight, 1),
        None => (style, 0),
    };
    weight.parse().ok().map(|weight| (italic, weight))
}

pub fn stylesheet_url(family: &str, styles: &[String]) -> String {
    let mut axes: Vec<(u8, u16)> = styles.iter().filter_map(|style| style_axis(style)).collect();
    axes.sort_unstable();
    axes.dedup();
    let tuples: Vec<String> = axes.iter().map(|(italic, weight)| format!("{italic},{weight}")).collect();
    format!("{STYLESHEET_URL}?family={}:ital,wght@{}", family.replace(' ', "+"), tuples.join(";"))
}

pub fn font_file_urls(stylesheet: &str) -> Vec<String> {
    let mut urls = Vec::new();
    for part in stylesheet.split("url(").skip(1) {
        let Some(end) = part.find(')') else { continue };
        let url = part[..end].trim_matches(|character| character == '\'' || character == '"');
        if url.starts_with(FONT_FILE_PREFIX) && !urls.iter().any(|known| known == url) {
            urls.push(url.to_string());
        }
    }
    urls
}

fn download_family(family: &GoogleFamily) -> Result<Vec<NewFont>, ApiError> {
    let stylesheet = get_bytes(&stylesheet_url(&family.family, &family.styles), MAX_CATALOG_BYTES)?;
    let urls = font_file_urls(&String::from_utf8_lossy(&stylesheet));
    if urls.is_empty() {
        return Err(unreadable_error());
    }
    let mut fonts = Vec::new();
    for url in urls {
        let data = get_bytes(&url, MAX_FONT_FILE_BYTES)?;
        let file_name = url.rsplit('/').next().unwrap_or("font.ttf").to_string();
        let Some(mut font) = read_font(&file_name, data) else {
            return Err(unreadable_error());
        };
        font.family = family.family.clone();
        font.file_name = format!("{}-{}{}.ttf", family.family.replace(' ', ""), font.weight, if font.style == "normal" { "" } else { "Italic" });
        fonts.push(font);
    }
    Ok(fonts)
}

pub async fn download(family_name: &str) -> Result<Vec<NewFont>, ApiError> {
    let families = catalog().await?;
    let family = families
        .iter()
        .find(|family| family.family.eq_ignore_ascii_case(family_name.trim()))
        .cloned()
        .ok_or((StatusCode::NOT_FOUND, format!("Google Fonts has no family named {family_name}")))?;
    tokio::task::spawn_blocking(move || download_family(&family)).await.map_err(crate::http::server_errors::hidden)?
}

#[cfg(test)]
mod tests {
    use super::{font_file_urls, parse_catalog, search_catalog, stylesheet_url};

    const CATALOG: &str = ")]}'\n{\"familyMetadataList\":[\
        {\"family\":\"Roboto Slab\",\"category\":\"Serif\",\"popularity\":20,\"fonts\":{\"400\":{},\"700\":{}}},\
        {\"family\":\"Roboto\",\"category\":\"Sans Serif\",\"popularity\":1,\"fonts\":{\"400\":{},\"400i\":{},\"700\":{}}},\
        {\"family\":\"Open Sans\",\"category\":\"Sans Serif\",\"popularity\":2,\"fonts\":{\"400\":{}}}]}";

    #[test]
    fn reads_the_catalog_after_the_safety_prefix() {
        let families = parse_catalog(CATALOG).unwrap();
        assert_eq!(families.len(), 3);
        assert_eq!(families[1].family, "Roboto");
        assert_eq!(families[1].styles.len(), 3);
    }

    #[test]
    fn search_puts_names_that_start_with_the_query_first() {
        let families = parse_catalog(CATALOG).unwrap();
        let found = search_catalog(&families, "rob");
        assert_eq!(found[0].family, "Roboto");
        assert_eq!(found[1].family, "Roboto Slab");
        assert!(search_catalog(&families, "sans").iter().any(|family| family.family == "Open Sans"));
    }

    #[test]
    fn builds_a_stylesheet_url_for_every_weight_and_italic() {
        let styles = vec!["700".to_string(), "400i".to_string(), "400".to_string()];
        assert_eq!(
            stylesheet_url("Roboto Slab", &styles),
            "https://fonts.googleapis.com/css2?family=Roboto+Slab:ital,wght@0,400;0,700;1,400"
        );
    }

    #[test]
    fn keeps_only_font_links_from_google() {
        let css = "@font-face { src: url(https://fonts.gstatic.com/s/roboto/v1/a.ttf) format('truetype'); }\n\
                   @font-face { src: url('https://evil.example/b.ttf') format('truetype'); }\n\
                   @font-face { src: url(https://fonts.gstatic.com/s/roboto/v1/a.ttf) format('truetype'); }";
        assert_eq!(font_file_urls(css), vec!["https://fonts.gstatic.com/s/roboto/v1/a.ttf".to_string()]);
    }
}
