use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::Json;
use serde::{Deserialize, Serialize};

use crate::accounts::sessions::CurrentSession;
use crate::db::{sql, sql_owned};
use crate::AppState;

type ApiError = (StatusCode, String);

const MAX_SUGGESTIONS: usize = 8;
const MAX_QUERY_LENGTH: usize = 254;
const EXACT_LOOKUPS_PER_WINDOW: u32 = 20;
const EXACT_LOOKUP_WINDOW: Duration = Duration::from_secs(60);
const USERS_PER_QUERY: usize = 200;

const SHARED_BY_ACCOUNT: [&str; 4] = [
    "SELECT c.user_id, c.created_at FROM collaborators c INNER JOIN documents d ON d.id = c.document_id WHERE d.owner_id = $1",
    "SELECT c.user_id, c.created_at FROM project_collaborators c INNER JOIN projects p ON p.id = c.project_id WHERE p.owner_id = $1",
    "SELECT c.user_id, c.created_at FROM folder_collaborators c INNER JOIN folders f ON f.id = c.folder_id WHERE f.owner_id = $1",
    "SELECT m.user_id, m.created_at FROM package_members m INNER JOIN packages p ON p.id = m.package_id WHERE p.owner_id = $1",
];

const SHARED_WITH_USER: [&str; 4] = [
    "SELECT d.owner_id, c.created_at FROM collaborators c INNER JOIN documents d ON d.id = c.document_id WHERE c.user_id = $1",
    "SELECT p.owner_id, c.created_at FROM project_collaborators c INNER JOIN projects p ON p.id = c.project_id WHERE c.user_id = $1",
    "SELECT f.owner_id, c.created_at FROM folder_collaborators c INNER JOIN folders f ON f.id = c.folder_id WHERE c.user_id = $1",
    "SELECT p.owner_id, m.created_at FROM package_members m INNER JOIN packages p ON p.id = m.package_id WHERE m.user_id = $1",
];

const TEAMMATES: &str = "SELECT other.user_id, other.created_at FROM team_members mine \
     INNER JOIN team_members other ON other.team_id = mine.team_id WHERE mine.user_id = $1";

#[derive(Deserialize)]
pub struct PeopleQuery {
    #[serde(default)]
    pub query: String,
}

#[derive(Serialize, Clone)]
pub struct Person {
    pub id: String,
    pub username: String,
    pub email: String,
    pub known: bool,
}

#[derive(Default, Clone)]
struct Closeness {
    times: u32,
    latest: String,
}

fn exact_lookups() -> &'static Mutex<HashMap<String, (Instant, u32)>> {
    static LOOKUPS: OnceLock<Mutex<HashMap<String, (Instant, u32)>>> = OnceLock::new();
    LOOKUPS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn allow_exact_lookup(user_id: &str) -> bool {
    let Ok(mut lookups) = exact_lookups().lock() else { return false };
    lookups.retain(|_, (started, _)| started.elapsed() < EXACT_LOOKUP_WINDOW);
    let (_, count) = lookups.entry(user_id.to_string()).or_insert((Instant::now(), 0));
    *count += 1;
    *count <= EXACT_LOOKUPS_PER_WINDOW
}

pub fn looks_like_full_email(query: &str) -> bool {
    let Some((name, domain)) = query.split_once('@') else { return false };
    !name.is_empty() && !domain.contains('@') && domain.split('.').filter(|part| !part.is_empty()).count() >= 2 && !domain.ends_with('.')
}

pub fn matches(query: &str, username: &str, email: &str) -> bool {
    let query = query.trim().to_lowercase();
    query.is_empty() || username.to_lowercase().contains(&query) || email.to_lowercase().starts_with(&query)
}

async fn rows(state: &AppState, statement: &'static str, id: &str) -> Vec<(String, String)> {
    sqlx::query_as::<_, (String, String)>(sql(statement)).bind(id).fetch_all(&state.db).await.unwrap_or_default()
}

fn note(contacts: &mut HashMap<String, Closeness>, rows: Vec<(String, String)>) {
    for (user_id, created_at) in rows {
        let entry = contacts.entry(user_id).or_default();
        entry.times += 1;
        if created_at > entry.latest {
            entry.latest = created_at;
        }
    }
}

async fn contacts(state: &AppState, user_id: &str) -> HashMap<String, Closeness> {
    let team_ids: Vec<String> = sqlx::query_as::<_, (String,)>(sql("SELECT team_id FROM team_members WHERE user_id = $1"))
        .bind(user_id)
        .fetch_all(&state.db)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|(team_id,)| team_id)
        .collect();

    let mut found = HashMap::new();
    for account_id in std::iter::once(user_id.to_string()).chain(team_ids) {
        for statement in SHARED_BY_ACCOUNT {
            note(&mut found, rows(state, statement, &account_id).await);
        }
    }
    for statement in SHARED_WITH_USER {
        note(&mut found, rows(state, statement, user_id).await);
    }
    note(&mut found, rows(state, TEAMMATES, user_id).await);
    found.remove(user_id);
    found
}

async fn people_by_id(state: &AppState, ids: &[String]) -> Vec<(String, String, String)> {
    let mut people = Vec::new();
    for batch in ids.chunks(USERS_PER_QUERY) {
        let placeholders = (1..=batch.len()).map(|index| format!("${index}")).collect::<Vec<_>>().join(", ");
        let statement = format!(
            "SELECT id, username, email FROM users WHERE id IN ({placeholders}) AND account_kind = 'user' AND email IS NOT NULL"
        );
        let mut query = sqlx::query_as::<_, (String, String, String)>(sql_owned(statement));
        for id in batch {
            query = query.bind(id);
        }
        people.extend(query.fetch_all(&state.db).await.unwrap_or_default());
    }
    people
}

async fn person_with_email(state: &AppState, email: &str) -> Option<(String, String, String)> {
    sqlx::query_as::<_, (String, String, String)>(sql(
        "SELECT id, username, email FROM users WHERE LOWER(email) = LOWER($1) AND account_kind = 'user'",
    ))
    .bind(email)
    .fetch_optional(&state.db)
    .await
    .ok()
    .flatten()
}

pub async fn suggestions(
    State(state): State<AppState>,
    session: CurrentSession,
    Query(request): Query<PeopleQuery>,
) -> Result<Json<Vec<Person>>, ApiError> {
    let user_id = session.0.user_id;
    let query = request.query.trim().to_string();
    if query.len() > MAX_QUERY_LENGTH || !super::people_policy::load_policy(&state).await.suggestions_enabled {
        return Ok(Json(Vec::new()));
    }

    let closeness = contacts(&state, &user_id).await;
    let ids: Vec<String> = closeness.keys().cloned().collect();
    let mut known: Vec<(Closeness, Person)> = people_by_id(&state, &ids)
        .await
        .into_iter()
        .filter(|(_, username, email)| matches(&query, username, email))
        .map(|(id, username, email)| (closeness[&id].clone(), Person { id, username, email, known: true }))
        .collect();
    known.sort_by(|(left, _), (right, _)| right.times.cmp(&left.times).then_with(|| right.latest.cmp(&left.latest)));
    let mut people: Vec<Person> = known.into_iter().take(MAX_SUGGESTIONS).map(|(_, person)| person).collect();

    let already_listed = people.iter().any(|person| person.email.eq_ignore_ascii_case(&query));
    if looks_like_full_email(&query) && !already_listed && allow_exact_lookup(&user_id) {
        if let Some((id, username, email)) = person_with_email(&state, &query).await.filter(|(id, _, _)| *id != user_id) {
            people.insert(0, Person { id, username, email, known: false });
        }
    }
    Ok(Json(people))
}

#[cfg(test)]
mod tests {
    use super::{looks_like_full_email, matches};

    #[test]
    fn only_complete_addresses_count_as_emails() {
        assert!(looks_like_full_email("ana@example.com"));
        assert!(looks_like_full_email("ana.smith@mail.example.org"));
        assert!(!looks_like_full_email("ana@"));
        assert!(!looks_like_full_email("ana@example"));
        assert!(!looks_like_full_email("ana@example."));
        assert!(!looks_like_full_email("@example.com"));
        assert!(!looks_like_full_email("ana"));
    }

    #[test]
    fn matches_names_anywhere_and_emails_from_the_start() {
        assert!(matches("smi", "Ana Smith", "ana@example.com"));
        assert!(matches("ana@ex", "Ana Smith", "ana@example.com"));
        assert!(!matches("example.com", "Ana Smith", "ana@example.com"));
        assert!(matches("", "Ana Smith", "ana@example.com"));
    }
}
