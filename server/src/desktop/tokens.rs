use chrono::{DateTime, NaiveDateTime, TimeDelta, Utc};

use crate::db::sql;
use crate::AppState;

const IDLE_LIMIT_DAYS: i64 = 90;
const TOKEN_USE_INTERVAL_SECONDS: i64 = 60;

pub struct DeviceToken {
    pub id: String,
    pub user_id: String,
}

fn parse_time(value: &str) -> Option<DateTime<Utc>> {
    if let Ok(time) = DateTime::parse_from_rfc3339(value) {
        return Some(time.with_timezone(&Utc));
    }
    NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M:%S").ok().map(|time| time.and_utc())
}

fn is_idle_too_long(created_at: &str, last_used_at: Option<&str>, now: DateTime<Utc>) -> bool {
    let last_activity = last_used_at.and_then(parse_time).or_else(|| parse_time(created_at));
    last_activity.is_none_or(|time| now.signed_duration_since(time) > TimeDelta::days(IDLE_LIMIT_DAYS))
}

fn was_used_recently(last_used_at: Option<&str>, now: DateTime<Utc>) -> bool {
    last_used_at
        .and_then(parse_time)
        .is_some_and(|used_at| now.signed_duration_since(used_at).num_seconds() < TOKEN_USE_INTERVAL_SECONDS)
}

pub async fn find_device_token(state: &AppState, token_hash: &str) -> Result<Option<DeviceToken>, sqlx::Error> {
    let row = sqlx::query_as::<_, (String, String, String, Option<String>)>(sql(
        "SELECT id, user_id, created_at, last_used_at FROM device_tokens WHERE token_hash = $1",
    ))
    .bind(token_hash)
    .fetch_optional(&state.db)
    .await?;
    let Some((id, user_id, created_at, last_used_at)) = row else {
        return Ok(None);
    };
    let now = Utc::now();
    if is_idle_too_long(&created_at, last_used_at.as_deref(), now) {
        return Ok(None);
    }
    if !was_used_recently(last_used_at.as_deref(), now) {
        sqlx::query(sql("UPDATE device_tokens SET last_used_at = $1 WHERE id = $2"))
            .bind(now.to_rfc3339())
            .bind(&id)
            .execute(&state.db)
            .await?;
    }
    Ok(Some(DeviceToken { id, user_id }))
}

pub async fn disconnect_device(state: &AppState, device_id: &str) {
    let presence = state.device_presence.lock().await;
    if let Some(entry) = presence.get(device_id) {
        let _ = entry.stop.send(true);
    }
    drop(presence);
    crate::sharing::access::revoke_device_sessions(state, device_id).await;
}

pub async fn revoke_all_devices(state: &AppState, user_id: &str) -> Result<(), sqlx::Error> {
    let device_ids = sqlx::query_as::<_, (String,)>(sql("SELECT id FROM device_tokens WHERE user_id = $1"))
        .bind(user_id)
        .fetch_all(&state.db)
        .await?;
    sqlx::query(sql("DELETE FROM device_tokens WHERE user_id = $1")).bind(user_id).execute(&state.db).await?;
    for (device_id,) in device_ids {
        disconnect_device(state, &device_id).await;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expires_tokens_after_long_idle_periods() {
        let now = parse_time("2026-12-01T12:00:00+00:00").unwrap();
        assert!(!is_idle_too_long("2026-11-01T12:00:00+00:00", None, now));
        assert!(is_idle_too_long("2026-01-01T12:00:00+00:00", None, now));
        assert!(!is_idle_too_long("2026-01-01T12:00:00+00:00", Some("2026-11-30T12:00:00+00:00"), now));
        assert!(!is_idle_too_long("2026-11-01 12:00:00", None, now));
        assert!(is_idle_too_long("not a time", None, now));
    }
}
