mod access;
pub mod accounts;
pub mod cache_cleanup;
mod file_rules;
mod import;
pub mod links;
mod local_files;
mod locks;
pub mod new_project;
pub mod policy;
pub mod pull;
pub mod push;
mod rate_limit;
mod remote;
mod repo_settings;
mod snapshot;
pub mod ssh;
pub mod status;
mod sync_plan;

use axum::http::StatusCode;

pub use remote::forget_ssh_sessions;

pub type ApiError = (StatusCode, String);

pub fn internal_error(error: sqlx::Error) -> ApiError {
    crate::http::server_errors::hidden(error)
}
