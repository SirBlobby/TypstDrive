use super::appearance::EmailMode;
use super::brand::EmailBrand;
use super::templates::{self, Template};
use super::OutgoingMessage;

struct Email<'a> {
    template: &'a Template,
    subject: String,
    heading: &'a str,
    preheader: String,
    button: Option<(&'a str, &'a str)>,
    code: Option<&'a str>,
    values: Vec<(&'static str, String)>,
}

pub struct SharedItem<'a> {
    pub kind: &'a str,
    pub name: &'a str,
    pub link: Option<&'a str>,
}

fn rendered(template: &str, colors: &[(&'static str, String)], values: &[(&'static str, String)]) -> String {
    templates::render(template, &[values, colors].concat(), true)
}

fn site_line(colors: &[(&'static str, String)]) -> String {
    crate::http::site_url::public_url()
        .map(|url| rendered(templates::SITE_LINE, colors, &[("url", url)]))
        .unwrap_or_default()
}

fn logo(brand: &EmailBrand) -> String {
    brand
        .logo_url
        .as_ref()
        .map(|url| rendered(templates::LOGO, &[], &[("logo_url", url.clone())]))
        .unwrap_or_default()
}

fn dark_style(brand: &EmailBrand) -> String {
    match brand.mode {
        EmailMode::Auto => rendered(templates::DARK_STYLE, &brand.palettes.dark.values(), &[]),
        EmailMode::Light | EmailMode::Dark => String::new(),
    }
}

fn colors_for(brand: &EmailBrand) -> Vec<(&'static str, String)> {
    match brand.mode {
        EmailMode::Dark => brand.palettes.dark.values(),
        EmailMode::Auto | EmailMode::Light => brand.palettes.light.values(),
    }
}

fn build(brand: &EmailBrand, email: Email) -> OutgoingMessage {
    let colors = colors_for(brand);
    let mut values = email.values;
    values.push(("site_name", brand.site_name.clone()));
    if let Some((label, link)) = email.button {
        values.push(("link", link.to_string()));
        values.push(("button", rendered(templates::BUTTON, &colors, &[("label", label.to_string()), ("link", link.to_string())])));
    }
    if let Some(code) = email.code {
        values.push(("code", code.to_string()));
        values.push(("code_block", rendered(templates::CODE, &colors, &[("code", code.to_string())])));
    }

    let html = rendered(
        templates::LAYOUT,
        &colors,
        &[
            ("subject", email.subject.clone()),
            ("heading", email.heading.to_string()),
            ("preheader", email.preheader),
            ("content", rendered(email.template.html, &colors, &values)),
            ("site_name", brand.site_name.clone()),
            ("color_scheme", brand.mode.color_scheme().to_string()),
            ("dark_style", dark_style(brand)),
            ("logo", logo(brand)),
            ("site_line", site_line(&colors)),
        ],
    );
    let text = templates::render(email.template.text, &values, false).trim().to_string() + "\n";

    OutgoingMessage { subject: email.subject, text, html }
}

pub fn email_verification(brand: &EmailBrand, username: &str, link: &str, code: &str, code_minutes: i64) -> OutgoingMessage {
    build(brand, Email {
        template: &templates::EMAIL_VERIFICATION,
        subject: "Confirm your email address".to_string(),
        heading: "Confirm your email",
        preheader: "Enter the code or open the link to confirm your email address.".to_string(),
        button: Some(("Confirm email", link)),
        code: Some(code),
        values: vec![
            ("username", username.to_string()),
            ("minutes", code_minutes.to_string()),
        ],
    })
}

pub fn password_reset(brand: &EmailBrand, username: &str, link: &str) -> OutgoingMessage {
    build(brand, Email {
        template: &templates::PASSWORD_RESET,
        subject: "Reset your password".to_string(),
        heading: "Reset your password",
        preheader: "Use this link within 1 hour to choose a new password.".to_string(),
        button: Some(("Choose a new password", link)),
        code: None,
        values: vec![("username", username.to_string())],
    })
}

pub fn sign_in_code(brand: &EmailBrand, username: &str, code: &str, minutes: i64) -> OutgoingMessage {
    build(brand, Email {
        template: &templates::SIGN_IN_CODE,
        subject: format!("Your {} sign-in code is {code}", brand.site_name),
        heading: "Your sign-in code",
        preheader: format!("Enter this code to sign in to {}.", brand.site_name),
        button: None,
        code: Some(code),
        values: vec![
            ("username", username.to_string()),
            ("minutes", minutes.to_string()),
        ],
    })
}

pub fn test_message(brand: &EmailBrand, admin_name: &str) -> OutgoingMessage {
    build(brand, Email {
        template: &templates::TEST_MESSAGE,
        subject: format!("{} test email", brand.site_name),
        heading: "Email is working",
        preheader: format!("Outgoing email from {} is set up correctly.", brand.site_name),
        button: None,
        code: None,
        values: vec![("admin", admin_name.to_string())],
    })
}

pub fn team_invitation(brand: &EmailBrand, team_name: &str, inviter_name: &str, role: &str, link: Option<&str>) -> OutgoingMessage {
    let label = format!("Open {}", brand.site_name);
    build(brand, Email {
        template: &templates::TEAM_INVITATION,
        subject: format!("You were added to {team_name}"),
        heading: "You joined a team",
        preheader: format!("You now have access to a team space on {}.", brand.site_name),
        button: link.map(|link| (label.as_str(), link)),
        code: None,
        values: vec![
            ("team", team_name.to_string()),
            ("inviter", inviter_name.to_string()),
            ("role", role.to_string()),
        ],
    })
}

fn role_action(role: &str) -> &'static str {
    match role {
        "editor" => "view and edit it",
        "suggester" => "view it and suggest changes",
        _ => "view it",
    }
}

pub fn item_shared(brand: &EmailBrand, username: &str, inviter_name: &str, item: SharedItem, role: &str) -> OutgoingMessage {
    let label = format!("Open {}", item.kind);
    build(brand, Email {
        template: &templates::ITEM_SHARED,
        subject: format!("{inviter_name} shared \"{}\" with you", item.name),
        heading: "Shared with you",
        preheader: format!("{inviter_name} gave you access to a {} on {}.", item.kind, brand.site_name),
        button: item.link.map(|link| (label.as_str(), link)),
        code: None,
        values: vec![
            ("username", username.to_string()),
            ("inviter", inviter_name.to_string()),
            ("kind", item.kind.to_string()),
            ("item", item.name.to_string()),
            ("role_action", role_action(role).to_string()),
        ],
    })
}

pub fn ownership_offered(brand: &EmailBrand, username: &str, owner_name: &str, item: SharedItem) -> OutgoingMessage {
    build(brand, Email {
        template: &templates::OWNERSHIP_OFFERED,
        subject: format!("{owner_name} wants to give you \"{}\"", item.name),
        heading: "Ownership offered to you",
        preheader: format!("Accept or decline in the drive on {}.", brand.site_name),
        button: item.link.map(|link| ("Review in the drive", link)),
        code: None,
        values: vec![
            ("username", username.to_string()),
            ("owner", owner_name.to_string()),
            ("kind", item.kind.to_string()),
            ("item", item.name.to_string()),
        ],
    })
}

pub struct NotificationEmail {
    pub subject: String,
    pub summary: String,
    pub preview: Option<String>,
    pub link: Option<String>,
}

pub fn notification(brand: &EmailBrand, username: &str, email: &NotificationEmail) -> OutgoingMessage {
    let colors = colors_for(brand);
    let preview = email.preview.clone().unwrap_or_default();
    let quote = if preview.is_empty() { String::new() } else { rendered(templates::QUOTE, &colors, &[("text", preview.clone())]) };
    build(brand, Email {
        template: &templates::NOTIFICATION,
        subject: email.subject.clone(),
        heading: "Notification",
        preheader: email.summary.clone(),
        button: email.link.as_deref().map(|link| ("Open", link)),
        code: None,
        values: vec![
            ("username", username.to_string()),
            ("summary", email.summary.clone()),
            ("quote", quote),
            ("quote_text", preview),
        ],
    })
}

pub fn digest(brand: &EmailBrand, username: &str, entries: &[NotificationEmail], link: Option<&str>) -> OutgoingMessage {
    let colors = colors_for(brand);
    let html_entries: String = entries
        .iter()
        .map(|entry| {
            rendered(templates::DIGEST_ENTRY, &colors, &[
                ("summary", entry.summary.clone()),
                ("preview", entry.preview.clone().unwrap_or_default()),
                ("entry_link", entry.link.clone().unwrap_or_default()),
            ])
        })
        .collect();
    let text_entries = entries
        .iter()
        .map(|entry| format!("- {}{}", entry.summary, entry.preview.as_deref().map(|preview| format!("\n  {preview}")).unwrap_or_default()))
        .collect::<Vec<_>>()
        .join("\n");
    let count = entries.len();
    build(brand, Email {
        template: &templates::DIGEST,
        subject: format!("{count} new {} on {}", if count == 1 { "notification" } else { "notifications" }, brand.site_name),
        heading: "Your summary",
        preheader: entries.first().map(|entry| entry.summary.clone()).unwrap_or_default(),
        button: link.map(|link| ("Open the drive", link)),
        code: None,
        values: vec![("username", username.to_string()), ("entries", html_entries), ("entries_text", text_entries)],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::email::palette::{EmailPalettes, DEFAULT_THEME};

    fn html(mode: EmailMode) -> String {
        let brand = EmailBrand {
            site_name: "Docs & Co".to_string(),
            logo_url: None,
            palettes: EmailPalettes::builtin(DEFAULT_THEME).unwrap(),
            mode,
        };
        email_verification(&brand, "<ana>", "https://example.com/verify", "123456", 30).html
    }

    #[test]
    fn emails_use_the_chosen_mode() {
        assert!(html(EmailMode::Light).contains("background-color:#ffffff"));
        assert!(html(EmailMode::Dark).contains("background-color:#121212"));
        assert!(html(EmailMode::Auto).contains("prefers-color-scheme: dark"));
        assert!(!html(EmailMode::Light).contains("prefers-color-scheme: dark"));
    }

    #[test]
    fn every_placeholder_is_filled_and_escaped() {
        let html = html(EmailMode::Auto);
        assert!(!html.contains("{{") && !html.contains("color:;"));
        assert!(html.contains("Hi &lt;ana&gt;") && html.contains("Docs &amp; Co") && html.contains("123456"));
    }
}
