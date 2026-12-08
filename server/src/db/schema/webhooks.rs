use super::{Table, plain, created_at, flag, required_reference, optional_reference};

pub const TABLES: &[Table] = &[
    Table {
        name: "webhooks",
        columns: &[
            plain("id", "TEXT PRIMARY KEY"),
            required_reference("account_id", "users", "TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE"),
            plain("name", "TEXT NOT NULL"),
            plain("url", "TEXT NOT NULL"),
            plain("secret", "TEXT NOT NULL"),
            plain("events", "TEXT NOT NULL"),
            flag("disabled"),
            optional_reference("created_by", "users", "TEXT REFERENCES users(id) ON DELETE SET NULL"),
            created_at("created_at"),
        ],
        constraints: &[],
    },
    Table {
        name: "webhook_deliveries",
        columns: &[
            plain("id", "TEXT PRIMARY KEY"),
            required_reference("webhook_id", "webhooks", "TEXT NOT NULL REFERENCES webhooks(id) ON DELETE CASCADE"),
            plain("event", "TEXT NOT NULL"),
            plain("status_code", "{integer}"),
            plain("error", "TEXT"),
            plain("attempts", "{integer} NOT NULL DEFAULT 1"),
            created_at("created_at"),
        ],
        constraints: &[],
    },
];
