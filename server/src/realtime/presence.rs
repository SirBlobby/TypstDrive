use std::sync::Mutex;

use serde_json::Value;
use yrs::sync::protocol::{Message, MessageReader};
use yrs::sync::AwarenessUpdate;
use yrs::updates::decoder::DecoderV1;

const MAX_PRESENCE_FRAME_BYTES: usize = 64 * 1024;
const ANONYMOUS_NAME: &str = "Anonymous";

pub struct PresenceGuard {
    user_id: Option<String>,
    username: String,
    client_id: Mutex<Option<u64>>,
}

impl PresenceGuard {
    pub fn new(user_id: Option<String>, username: Option<String>) -> Self {
        Self { user_id, username: username.unwrap_or_else(|| ANONYMOUS_NAME.to_string()), client_id: Mutex::new(None) }
    }

    pub fn allows(&self, bytes: &[u8]) -> bool {
        let mut decoder = DecoderV1::from(bytes);
        for message in MessageReader::new(&mut decoder) {
            match message {
                Ok(Message::Awareness(update)) => {
                    if bytes.len() > MAX_PRESENCE_FRAME_BYTES || !self.allows_update(&update) {
                        return false;
                    }
                }
                Ok(_) => {}
                Err(_) => return false,
            }
        }
        true
    }

    fn allows_update(&self, update: &AwarenessUpdate) -> bool {
        update.clients.iter().all(|(client_id, entry)| self.owns_client(*client_id) && self.is_own_identity(&entry.json))
    }

    fn owns_client(&self, client_id: u64) -> bool {
        let Ok(mut owned) = self.client_id.lock() else {
            return false;
        };
        *owned.get_or_insert(client_id) == client_id
    }

    fn is_own_identity(&self, json: &str) -> bool {
        let Ok(state) = serde_json::from_str::<Value>(json) else {
            return false;
        };
        let Some(user) = state.get("user") else {
            return true;
        };
        let claimed_id = user.get("id").and_then(Value::as_str);
        let claimed_name = user.get("name").and_then(Value::as_str);
        claimed_id == self.user_id.as_deref() && claimed_name == Some(self.username.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn guard() -> PresenceGuard {
        PresenceGuard::new(Some("alice-id".to_string()), Some("alice".to_string()))
    }

    #[test]
    fn accepts_own_identity_and_rejects_others() {
        assert!(guard().is_own_identity(r#"{"user":{"id":"alice-id","name":"alice"}}"#));
        assert!(guard().is_own_identity(r#"{"activeFile":"x"}"#));
        assert!(guard().is_own_identity("null"));
        assert!(!guard().is_own_identity(r#"{"user":{"id":"bob-id","name":"bob"}}"#));
        assert!(!guard().is_own_identity(r#"{"user":{"id":"alice-id","name":"bob"}}"#));
        assert!(!guard().is_own_identity("not json"));
    }

    #[test]
    fn anonymous_people_must_stay_anonymous() {
        let guard = PresenceGuard::new(None, None);
        assert!(guard.is_own_identity(r#"{"user":{"id":null,"name":"Anonymous"}}"#));
        assert!(!guard.is_own_identity(r#"{"user":{"id":"alice-id","name":"alice"}}"#));
    }

    #[test]
    fn locks_to_the_first_client() {
        let guard = guard();
        assert!(guard.owns_client(7));
        assert!(guard.owns_client(7));
        assert!(!guard.owns_client(8));
    }
}
