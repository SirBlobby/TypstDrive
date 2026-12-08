use super::{Column, CopyRule, Table, plain, created_at, required_reference, optional_reference};

const INSTANT: CopyRule = CopyRule::DefaultWhenNull("'instant'");

pub const TABLES: &[Table] = &[
    Table {
        name: "notifications",
        columns: &[
            plain("id", "TEXT PRIMARY KEY"),
            required_reference("user_id", "users", "TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE"),
            plain("kind", "TEXT NOT NULL"),
            plain("item_kind", "TEXT NOT NULL"),
            plain("item_id", "TEXT NOT NULL"),
            plain("file_id", "TEXT"),
            plain("comment_id", "TEXT"),
            optional_reference("actor_id", "users", "TEXT REFERENCES users(id) ON DELETE SET NULL"),
            plain("preview", "TEXT"),
            created_at("created_at"),
            plain("read_at", "TEXT"),
            plain("emailed_at", "TEXT"),
        ],
        constraints: &[],
    },
    Table {
        name: "notification_settings",
        columns: &[
            required_reference("user_id", "users", "TEXT PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE"),
            Column { name: "email_mentions", definition: "TEXT NOT NULL DEFAULT 'instant'", copy: INSTANT },
            Column { name: "email_assignments", definition: "TEXT NOT NULL DEFAULT 'instant'", copy: INSTANT },
            Column { name: "email_replies", definition: "TEXT NOT NULL DEFAULT 'instant'", copy: INSTANT },
            Column { name: "email_comments", definition: "TEXT NOT NULL DEFAULT 'daily'", copy: CopyRule::DefaultWhenNull("'daily'") },
            Column { name: "email_shares", definition: "TEXT NOT NULL DEFAULT 'instant'", copy: INSTANT },
            plain("last_digest_at", "TEXT"),
        ],
        constraints: &[],
    },
    Table {
        name: "muted_items",
        columns: &[
            required_reference("user_id", "users", "TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE"),
            plain("item_kind", "TEXT NOT NULL"),
            plain("item_id", "TEXT NOT NULL"),
            created_at("created_at"),
        ],
        constraints: &["PRIMARY KEY (user_id, item_kind, item_id)"],
    },
];
