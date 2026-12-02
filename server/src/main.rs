use axum_extra::extract::cookie::Key;
use sqlx::AnyPool;
use std::sync::Arc;
use std::collections::HashMap;
use tokio::sync::{broadcast, Mutex, RwLock};

use desktop::devices::{DeviceEvent, DevicePresence};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod accounts;
mod admin;
mod api;
mod citations;
mod cluster;
mod compile;
mod db;
mod desktop;
mod drive;
mod email;
mod file_storage;
mod git;
mod hashing;
mod metrics;
mod models;
mod origin_guard;
mod packages;
mod realtime;
mod remote_hosts;
mod request_context;
mod routes;
mod sealed_secrets;
mod security_headers;
mod server_errors;
mod sharing;
mod site_url;
mod teams;
mod templates;
mod themes;
mod trash;
mod upload_limits;
mod user_content;

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

pub type RateLimiterMap = Arc<Mutex<HashMap<String, (u32, std::time::Instant)>>>;

#[derive(Clone)]
pub struct AppState {
    pub live_rooms: Arc<Mutex<realtime::rooms::LiveRooms>>,
    pub db: AnyPool,
    pub key: Key,
    pub rate_limiter: RateLimiterMap,
    pub device_presence: Arc<Mutex<HashMap<String, DevicePresence>>>,
    pub device_events: Arc<Mutex<HashMap<String, broadcast::Sender<DeviceEvent>>>>,
    pub live_sessions: Arc<Mutex<sharing::live_sessions::LiveSessions>>,
    pub live_documents: Arc<Mutex<realtime::live_documents::LiveDocuments>>,
    pub cluster: Arc<cluster::Cluster>,
    pub file_storage: Arc<file_storage::FileStorage>,
    pub login_guard: Arc<accounts::login_guard::LoginGuard>,
    pub mailer: Arc<email::Mailer>,
    pub sso: Arc<accounts::sso::SsoRegistry>,
    pub themes: Arc<RwLock<themes::cache::ThemeCache>>,
}

impl axum::extract::FromRef<AppState> for Key {
    fn from_ref(state: &AppState) -> Self {
        state.key.clone()
    }
}

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "server=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("Starting TypstDrive Server");
    let _ = rustls::crypto::ring::default_provider().install_default();

    let db = db::init_db().await;
    git::forget_ssh_sessions();
    compile::compiler::spawn_cache_eviction();
    tokio::task::spawn_blocking(compile::preview::store::init);

    let key = match std::env::var("COOKIE_SECRET") {
        Ok(secret) => {
            let bytes = secret.as_bytes();
            if bytes.len() < 64 {
                tracing::warn!("COOKIE_SECRET is shorter than 64 bytes; sessions will not persist across restarts");
                Key::generate()
            } else {
                Key::from(bytes)
            }
        }
        Err(_) => {
            tracing::warn!("COOKIE_SECRET not set; generating a random key. Sessions will be invalidated on restart.");
            Key::generate()
        }
    };

    let cluster = Arc::new(cluster::Cluster::from_environment());
    let state = AppState {
        live_rooms: Arc::new(Mutex::new(HashMap::new())),
        db,
        key,
        rate_limiter: Arc::new(Mutex::new(HashMap::new())),
        device_presence: Arc::new(Mutex::new(HashMap::new())),
        device_events: Arc::new(Mutex::new(HashMap::new())),
        live_sessions: Arc::new(Mutex::new(HashMap::new())),
        live_documents: Arc::new(Mutex::new(HashMap::new())),
        cluster: cluster.clone(),
        file_storage: Arc::new(file_storage::FileStorage::from_environment()),
        login_guard: Arc::new(accounts::login_guard::LoginGuard::shared_through(cluster)),
        mailer: Arc::new(email::Mailer::from_environment()),
        sso: Arc::new(accounts::sso::SsoRegistry::from_environment()),
        themes: Arc::new(RwLock::new(themes::cache::ThemeCache::default())),
    };

    accounts::two_factor::reset_from_environment(&state).await;
    accounts::two_factor::secrets::reseal_legacy_secrets(&state).await;

    packages::handles::claim_for_existing_publishers(&state).await;
    themes::cache::load(&state).await;
    cluster::start(state.clone());
    file_storage::maintenance::spawn(state.clone());
    trash::purge::spawn(state.clone());
    sharing::live_sessions::spawn_rechecks(state.clone());
    metrics::start();
    api::usage_buffer::spawn(state.clone());
    compile::warm_up::spawn_start_up_warm_up(state.clone());
    compile::latex::policy::reload(&state).await;
    compile::lsp::policy::reload(&state).await;
    compile::live::policy::reload(&state).await;
    if compile::latex::policy::is_enabled() {
        compile::tectonic::warm_up();
    }

    let app = routes::build_router(state);

    let port = std::env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let (listener, addr) = bind_listener(&port).await;
    tracing::info!("Server listening on http://{}", addr);
    axum::serve(listener, app.into_make_service_with_connect_info::<std::net::SocketAddr>())
        .await
        .unwrap();
}

// HOST picks the listen address. Without it, listen on [::], which on Linux also
// accepts IPv4, so IPv6-only and dual-stack networks work too. Hosts with IPv6
// turned off cannot bind [::] and fall back to 0.0.0.0.
async fn bind_listener(port: &str) -> (tokio::net::TcpListener, String) {
    if let Some(host) = std::env::var("HOST").ok().filter(|host| !host.trim().is_empty()) {
        let addr = listen_address(host.trim(), port);
        let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
        return (listener, addr);
    }

    let dual_stack = listen_address("::", port);
    match tokio::net::TcpListener::bind(&dual_stack).await {
        Ok(listener) => (listener, dual_stack),
        Err(error) => {
            tracing::warn!("Could not listen on {}: {}. Falling back to IPv4 only.", dual_stack, error);
            let ipv4 = listen_address("0.0.0.0", port);
            let listener = tokio::net::TcpListener::bind(&ipv4).await.unwrap();
            (listener, ipv4)
        }
    }
}

fn listen_address(host: &str, port: &str) -> String {
    if host.contains(':') && !host.starts_with('[') {
        format!("[{}]:{}", host, port)
    } else {
        format!("{}:{}", host, port)
    }
}

#[cfg(test)]
mod listen_address_tests {
    use super::listen_address;

    #[test]
    fn brackets_ipv6_hosts() {
        assert_eq!(listen_address("::", "3000"), "[::]:3000");
        assert_eq!(listen_address("[::1]", "3000"), "[::1]:3000");
    }

    #[test]
    fn keeps_ipv4_and_names() {
        assert_eq!(listen_address("0.0.0.0", "3000"), "0.0.0.0:3000");
        assert_eq!(listen_address("localhost", "3000"), "localhost:3000");
    }
}
