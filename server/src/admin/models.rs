use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct AdminUserView {
    pub id: String,
    pub username: String,
    pub email: String,
    #[serde(with = "crate::db::bool_flag")]
    pub is_admin: i64,
    #[serde(with = "crate::db::bool_flag")]
    pub email_verified: i64,
    pub created_at: String,
    #[serde(default)]
    #[sqlx(default)]
    pub two_factor_method: Option<String>,
    #[serde(with = "crate::db::bool_flag", default)]
    #[sqlx(default)]
    pub password_change_required: i64,
    #[serde(default)]
    #[sqlx(default)]
    pub avatar_updated_at: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AdminCreateUserRequest {
    pub username: String,
    pub email: String,
    pub is_admin: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateUserRequest {
    pub is_admin: Option<bool>,
    pub email_verified: Option<bool>,
    pub username: Option<String>,
    pub email: Option<String>,
}
