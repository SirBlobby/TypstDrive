use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use axum_extra::extract::cookie::SignedCookieJar;

use crate::{
    models::{Package, PackageVersion},
    packages::policy::{is_admin, load_policy},
    packages::visibility,
    AppState,
};
use crate::db::sql;

pub async fn list_packages(
    State(state): State<AppState>,
    jar: SignedCookieJar,
) -> Result<Json<Vec<Package>>, (StatusCode, String)> {
    let user_id = jar.get("session_user_id").map(|c| c.value().to_string())
        .ok_or((StatusCode::UNAUTHORIZED, "Not logged in".to_string()))?;

    let packages = if is_admin(&state, &user_id).await? {
        visibility::list_all(&state).await?
    } else {
        visibility::list_visible(&state, &user_id).await?
    };

    Ok(Json(packages))
}

pub async fn list_versions(
    State(state): State<AppState>,
    Path(package_id): Path<String>,
    jar: SignedCookieJar,
) -> Result<Json<Vec<PackageVersion>>, (StatusCode, String)> {
    let user_id = jar.get("session_user_id").map(|c| c.value().to_string())
        .ok_or((StatusCode::UNAUTHORIZED, "Not logged in".to_string()))?;

    let not_found = (StatusCode::NOT_FOUND, "Package not found".to_string());
    let package = visibility::find_by_id(&state, &package_id).await?.ok_or(not_found.clone())?;
    if !is_admin(&state, &user_id).await? && !visibility::can_view(&state, &package.id, &user_id).await {
        return Err(not_found);
    }

    let versions = sqlx::query_as::<_, PackageVersion>(
        sql("SELECT id, package_id, version, entrypoint, created_at \
         FROM package_versions WHERE package_id = $1 ORDER BY created_at DESC")
    )
    .bind(&package.id)
    .fetch_all(&state.db)
    .await
    .map_err(crate::server_errors::hidden)?;

    Ok(Json(versions))
}

pub async fn delete_package(
    State(state): State<AppState>,
    Path(package_id): Path<String>,
    jar: SignedCookieJar,
) -> Result<StatusCode, (StatusCode, String)> {
    let user_id = jar.get("session_user_id").map(|c| c.value().to_string())
        .ok_or((StatusCode::UNAUTHORIZED, "Not logged in".to_string()))?;

    let user_is_admin = is_admin(&state, &user_id).await?;
    if !user_is_admin && !load_policy(&state).await.allow_owner_delete {
        return Err((StatusCode::FORBIDDEN, "Only administrators can delete packages".to_string()));
    }

    let result = if user_is_admin {
        sqlx::query(sql("DELETE FROM packages WHERE id = $1"))
            .bind(&package_id)
            .execute(&state.db)
            .await
    } else {
        sqlx::query(sql("DELETE FROM packages WHERE id = $1 AND owner_id = $2"))
            .bind(&package_id)
            .bind(&user_id)
            .execute(&state.db)
            .await
    }
    .map_err(crate::server_errors::hidden)?;

    if result.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, "Package not found or unauthorized".to_string()));
    }

    Ok(StatusCode::NO_CONTENT)
}
