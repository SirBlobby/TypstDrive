use super::{Column, CopyRule, Table, plain, created_at, required_reference, optional_reference};

pub const TABLES: &[Table] = &[
    Table {
        name: "snippets",
        columns: &[
            plain("id", "TEXT PRIMARY KEY"),
            required_reference("account_id", "users", "TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE"),
            plain("name", "TEXT NOT NULL"),
            plain("shortcut", "TEXT NOT NULL"),
            plain("body", "TEXT NOT NULL"),
            Column { name: "language", definition: "TEXT NOT NULL DEFAULT 'any'", copy: CopyRule::DefaultWhenNull("'any'") },
            optional_reference("created_by", "users", "TEXT REFERENCES users(id) ON DELETE SET NULL"),
            created_at("updated_at"),
        ],
        constraints: &[],
    },
    Table {
        name: "drawing_libraries",
        columns: &[
            required_reference("account_id", "users", "TEXT PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE"),
            plain("items", "TEXT NOT NULL"),
            created_at("updated_at"),
        ],
        constraints: &[],
    },
    Table {
        name: "drawing_templates",
        columns: &[
            required_reference("document_id", "documents", "TEXT PRIMARY KEY REFERENCES documents(id) ON DELETE CASCADE"),
            created_at("created_at"),
        ],
        constraints: &[],
    },
];
