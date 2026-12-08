use std::collections::HashSet;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;

use super::{mentions, notify, NewNotification, NotificationKind};
use crate::accounts::signed_in::SignedInUser;
use crate::db::{sql, sql_owned};
use crate::drive::comments::CommentView;
use crate::drive::people::{load_people, PersonSummary};
use crate::drive::review_target::{project_of_file, review_access, ReviewKind, ReviewTarget};
use crate::AppState;

type ApiError = (StatusCode, String);

const MAX_MENTIONABLE: usize = 200;

struct ItemContext {
    item_kind: &'static str,
    item_id: String,
    file_id: Option<String>,
}

async fn context_of(state: &AppState, target: &ReviewTarget) -> Option<ItemContext> {
    match target {
        ReviewTarget::Document { document_id } => Some(ItemContext { item_kind: "document", item_id: document_id.clone(), file_id: None }),
        ReviewTarget::ProjectFile { file_id } => {
            let project_id = project_of_file(state, file_id).await.ok()?;
            Some(ItemContext { item_kind: "project", item_id: project_id, file_id: Some(file_id.clone()) })
        }
    }
}

async fn item_owner(state: &AppState, context: &ItemContext) -> Option<String> {
    let statement = if context.item_kind == "document" { "SELECT owner_id FROM documents WHERE id = $1" } else { "SELECT owner_id FROM projects WHERE id = $1" };
    sqlx::query_as::<_, (String,)>(sql(statement))
        .bind(&context.item_id)
        .fetch_optional(&state.db)
        .await
        .ok()
        .flatten()
        .map(|(owner_id,)| owner_id)
}

async fn is_person(state: &AppState, user_id: &str) -> bool {
    sqlx::query_as::<_, (String,)>(sql("SELECT account_kind FROM users WHERE id = $1"))
        .bind(user_id)
        .fetch_optional(&state.db)
        .await
        .ok()
        .flatten()
        .is_some_and(|(kind,)| kind != "team")
}

async fn can_read(state: &AppState, target: &ReviewTarget, user_id: &str) -> bool {
    review_access(state, target, user_id).await.is_ok()
}

async fn thread_people(state: &AppState, kind: ReviewKind, root_id: &str) -> Vec<String> {
    let statement = format!("SELECT DISTINCT user_id FROM {} WHERE id = $1 OR parent_id = $1", kind.comments_table());
    sqlx::query_as::<_, (String,)>(sql_owned(statement))
        .bind(root_id)
        .fetch_all(&state.db)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|(user_id,)| user_id)
        .collect()
}

fn base(context: &ItemContext, comment: &CommentView, actor_id: &str, recipient_id: String, kind: NotificationKind) -> NewNotification {
    NewNotification {
        recipient_id,
        kind,
        item_kind: context.item_kind,
        item_id: context.item_id.clone(),
        file_id: context.file_id.clone(),
        comment_id: Some(comment.parent_id.clone().unwrap_or_else(|| comment.id.clone())),
        actor_id: actor_id.to_string(),
        preview: Some(comment.content.clone()),
    }
}

async fn send_comment_notifications(state: AppState, comment: CommentView, actor_id: String) {
    let Some(context) = context_of(&state, &comment.target).await else { return };
    if let Some(owner_id) = item_owner(&state, &context).await {
        emit_webhook(&state, &owner_id, "comment", &context, &comment, &actor_id);
    }
    let mut notified: HashSet<String> = HashSet::from([actor_id.clone()]);

    for mention in mentions::parse(&comment.content) {
        let user_id = mention.user_id.to_string();
        if notified.contains(&user_id) || !can_read(&state, &comment.target, &user_id).await {
            continue;
        }
        notified.insert(user_id.clone());
        emit_webhook(&state, &user_id, "mention", &context, &comment, &actor_id);
        notify(&state, base(&context, &comment, &actor_id, user_id, NotificationKind::Mention)).await;
    }

    if let Some(root_id) = &comment.parent_id {
        for user_id in thread_people(&state, comment.target.kind(), root_id).await {
            if notified.insert(user_id.clone()) {
                notify(&state, base(&context, &comment, &actor_id, user_id, NotificationKind::Reply)).await;
            }
        }
    } else if let Some(owner_id) = item_owner(&state, &context).await {
        if is_person(&state, &owner_id).await && notified.insert(owner_id.clone()) {
            notify(&state, base(&context, &comment, &actor_id, owner_id, NotificationKind::Comment)).await;
        }
    }
}

fn emit_webhook(state: &AppState, account_id: &str, event: &'static str, context: &ItemContext, comment: &CommentView, actor_id: &str) {
    crate::integrations::webhooks::emit(state, account_id, event, crate::integrations::webhooks::EventDetails {
        item_kind: context.item_kind,
        item_id: context.item_id.clone(),
        actor_id: actor_id.to_string(),
        text: Some(comment.content.clone()),
    });
}

pub fn comment_created(state: &AppState, comment: &CommentView, actor_id: &str) {
    let (state, comment, actor_id) = (state.clone(), comment.clone(), actor_id.to_string());
    tokio::spawn(send_comment_notifications(state, comment, actor_id));
}

pub fn comment_assigned(state: &AppState, comment: &CommentView, assignee_id: &str, actor_id: &str) {
    let (state, comment, assignee_id, actor_id) = (state.clone(), comment.clone(), assignee_id.to_string(), actor_id.to_string());
    tokio::spawn(async move {
        let Some(context) = context_of(&state, &comment.target).await else { return };
        notify(&state, base(&context, &comment, &actor_id, assignee_id, NotificationKind::Assigned)).await;
    });
}

async fn candidate_ids(state: &AppState, context: &ItemContext, owner_id: &str) -> Vec<String> {
    let collaborators = if context.item_kind == "document" {
        "SELECT user_id FROM collaborators WHERE document_id = $1"
    } else {
        "SELECT user_id FROM project_collaborators WHERE project_id = $1"
    };
    let mut ids = vec![owner_id.to_string()];
    for (statement, value) in [
        (collaborators, context.item_id.as_str()),
        ("SELECT user_id FROM team_members WHERE team_id = $1", owner_id),
        ("SELECT folder_collaborators.user_id FROM folder_collaborators INNER JOIN folders ON folders.id = folder_collaborators.folder_id WHERE folders.owner_id = $1", owner_id),
    ] {
        let rows = sqlx::query_as::<_, (String,)>(sql(statement)).bind(value).fetch_all(&state.db).await.unwrap_or_default();
        ids.extend(rows.into_iter().map(|(id,)| id));
    }
    ids.sort();
    ids.dedup();
    ids
}

pub async fn mentionable_people(
    State(state): State<AppState>,
    SignedInUser(user_id): SignedInUser,
    Path((kind, target_id)): Path<(String, String)>,
) -> Result<Json<Vec<PersonSummary>>, ApiError> {
    let target = match kind.as_str() {
        "document" => ReviewTarget::Document { document_id: target_id },
        "file" => ReviewTarget::ProjectFile { file_id: target_id },
        _ => return Err((StatusCode::BAD_REQUEST, "Unknown item kind".to_string())),
    };
    review_access(&state, &target, &user_id).await?;
    let Some(context) = context_of(&state, &target).await else {
        return Err((StatusCode::NOT_FOUND, "Item not found".to_string()));
    };
    let Some(owner_id) = item_owner(&state, &context).await else {
        return Err((StatusCode::NOT_FOUND, "Item not found".to_string()));
    };
    let mut allowed = Vec::new();
    for candidate in candidate_ids(&state, &context, &owner_id).await {
        if allowed.len() >= MAX_MENTIONABLE {
            break;
        }
        if is_person(&state, &candidate).await && can_read(&state, &target, &candidate).await {
            allowed.push(candidate);
        }
    }
    let directory = load_people(&state, &allowed).await;
    let mut people: Vec<PersonSummary> = allowed.iter().filter_map(|id| directory.get(id).cloned()).collect();
    people.sort_by_key(|person| person.name.to_lowercase());
    Ok(Json(people))
}
