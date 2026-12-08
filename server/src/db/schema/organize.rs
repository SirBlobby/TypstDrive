use super::{Table, plain, created_at, required_reference};

pub const TABLES: &[Table] = &[
    Table {
        name: "tags",
        columns: &[
            plain("id", "TEXT PRIMARY KEY"),
            required_reference("user_id", "users", "TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE"),
            plain("name", "TEXT NOT NULL"),
            plain("color", "TEXT NOT NULL"),
            created_at("created_at"),
        ],
        constraints: &["UNIQUE (user_id, name)"],
    },
    Table {
        name: "item_tags",
        columns: &[
            required_reference("tag_id", "tags", "TEXT NOT NULL REFERENCES tags(id) ON DELETE CASCADE"),
            plain("item_kind", "TEXT NOT NULL"),
            plain("item_id", "TEXT NOT NULL"),
            created_at("created_at"),
        ],
        constraints: &["PRIMARY KEY (tag_id, item_kind, item_id)"],
    },
    Table {
        name: "recent_items",
        columns: &[
            required_reference("user_id", "users", "TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE"),
            plain("item_kind", "TEXT NOT NULL"),
            plain("item_id", "TEXT NOT NULL"),
            created_at("opened_at"),
        ],
        constraints: &["PRIMARY KEY (user_id, item_kind, item_id)"],
    },
];
