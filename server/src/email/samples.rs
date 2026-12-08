use serde::Deserialize;

use super::brand::EmailBrand;
use super::messages::{self, SharedItem};
use super::OutgoingMessage;

const SAMPLE_USER: &str = "Ana";
const SAMPLE_COLLEAGUE: &str = "Sam";
const SAMPLE_CODE: &str = "482913";
const SAMPLE_MINUTES: i64 = 10;

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SampleMessage {
    EmailVerification,
    SignInCode,
    PasswordReset,
    TeamInvitation,
    ItemShared,
    OwnershipOffered,
    TestMessage,
}

pub fn sample(brand: &EmailBrand, kind: SampleMessage) -> OutgoingMessage {
    let link = crate::http::site_url::link("/example").unwrap_or_else(|| "https://example.com/example".to_string());
    let item = SharedItem { kind: "document", name: "Project report", link: Some(&link) };
    match kind {
        SampleMessage::EmailVerification => messages::email_verification(brand, SAMPLE_USER, &link, SAMPLE_CODE, SAMPLE_MINUTES),
        SampleMessage::SignInCode => messages::sign_in_code(brand, SAMPLE_USER, SAMPLE_CODE, SAMPLE_MINUTES),
        SampleMessage::PasswordReset => messages::password_reset(brand, SAMPLE_USER, &link),
        SampleMessage::TeamInvitation => messages::team_invitation(brand, "Research", SAMPLE_COLLEAGUE, "member", Some(&link)),
        SampleMessage::ItemShared => messages::item_shared(brand, SAMPLE_USER, SAMPLE_COLLEAGUE, item, "editor"),
        SampleMessage::OwnershipOffered => messages::ownership_offered(brand, SAMPLE_USER, SAMPLE_COLLEAGUE, item),
        SampleMessage::TestMessage => messages::test_message(brand, SAMPLE_USER),
    }
}
