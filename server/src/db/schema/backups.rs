use super::{Column, CopyRule, Table, plain, created_at, required_reference};

pub const TABLES: &[Table] = &[Table {
    name: "backup_targets",
    columns: &[
        plain("id", "TEXT PRIMARY KEY"),
        required_reference("account_id", "users", "TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE"),
        plain("name", "TEXT NOT NULL"),
        plain("kind", "TEXT NOT NULL"),
        plain("location", "TEXT NOT NULL"),
        plain("username", "TEXT"),
        plain("sealed_secret", "TEXT"),
        Column { name: "schedule", definition: "TEXT NOT NULL DEFAULT 'weekly'", copy: CopyRule::DefaultWhenNull("'weekly'") },
        Column { name: "keep_count", definition: "{integer} NOT NULL DEFAULT 4", copy: CopyRule::DefaultWhenNull("4") },
        plain("last_run_at", "TEXT"),
        plain("last_status", "TEXT"),
        created_at("created_at"),
    ],
    constraints: &[],
}];

pub const APP_PASSWORDS: &[Table] = &[Table {
    name: "app_passwords",
    columns: &[
        plain("id", "TEXT PRIMARY KEY"),
        required_reference("user_id", "users", "TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE"),
        plain("name", "TEXT NOT NULL"),
        plain("password_hash", "TEXT NOT NULL"),
        created_at("created_at"),
        plain("last_used_at", "TEXT"),
    ],
    constraints: &[],
}];
