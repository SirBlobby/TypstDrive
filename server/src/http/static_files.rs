use axum::http::{header, HeaderValue};
use axum::middleware::map_response;
use axum::response::Response;
use axum::routing::{get_service, MethodRouter};
use tower_http::services::{ServeDir, ServeFile};

const IMMUTABLE_CACHE: &str = "public, max-age=31536000, immutable";

async fn cache_when_found(mut response: Response) -> Response {
    if response.status().is_success() {
        response.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static(IMMUTABLE_CACHE));
    }
    response
}

pub fn hashed_assets<S>(static_dir: &str) -> MethodRouter<S>
where
    S: Clone + Send + Sync + 'static,
{
    get_service(ServeDir::new(static_dir).precompressed_br().precompressed_gzip()).layer(map_response(cache_when_found))
}

pub fn web_app(static_dir: &str) -> ServeDir<ServeFile> {
    let index_page = ServeFile::new(format!("{static_dir}/index.html")).precompressed_br().precompressed_gzip();
    ServeDir::new(static_dir).precompressed_br().precompressed_gzip().fallback(index_page)
}
