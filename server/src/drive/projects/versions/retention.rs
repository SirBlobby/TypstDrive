use crate::db::sql;
use crate::AppState;

async fn remove_unused_blobs(state: &AppState, project_id: &str) -> Result<(), sqlx::Error> {
    sqlx::query(sql(
        "DELETE FROM project_version_blobs WHERE project_id = $1 AND id NOT IN \
         (SELECT f.blob_id FROM project_version_files f JOIN project_versions v ON v.id = f.version_id WHERE v.project_id = $2)",
    ))
    .bind(project_id)
    .bind(project_id)
    .execute(&state.db)
    .await?;
    Ok(())
}

pub async fn prune_project(state: &AppState, project_id: &str, limit: i64) -> Result<u64, sqlx::Error> {
    let mut removed = 0;
    if limit > 0 {
        let version_ids = sqlx::query_as::<_, (String,)>(sql(
            "SELECT id FROM project_versions WHERE project_id = $1 ORDER BY created_at DESC, id DESC",
        ))
        .bind(project_id)
        .fetch_all(&state.db)
        .await?;

        for (version_id,) in version_ids.into_iter().skip(limit as usize) {
            sqlx::query(sql("DELETE FROM project_version_files WHERE version_id = $1"))
                .bind(&version_id)
                .execute(&state.db)
                .await?;
            removed += sqlx::query(sql("DELETE FROM project_versions WHERE id = $1"))
                .bind(&version_id)
                .execute(&state.db)
                .await?
                .rows_affected();
        }
    }
    remove_unused_blobs(state, project_id).await?;
    Ok(removed)
}

pub async fn enforce_limit(state: &AppState, project_id: &str) -> Result<u64, sqlx::Error> {
    let limit = crate::drive::documents::versions::retention::max_versions(state).await;
    prune_project(state, project_id, limit).await
}

pub async fn prune_all_projects(state: &AppState, limit: i64) -> Result<u64, sqlx::Error> {
    if limit <= 0 {
        return Ok(0);
    }
    let projects = sqlx::query_as::<_, (String,)>(sql(
        "SELECT project_id FROM project_versions GROUP BY project_id HAVING COUNT(*) > $1",
    ))
    .bind(limit)
    .fetch_all(&state.db)
    .await?;

    let mut removed = 0;
    for (project_id,) in projects {
        removed += prune_project(state, &project_id, limit).await?;
    }
    Ok(removed)
}
