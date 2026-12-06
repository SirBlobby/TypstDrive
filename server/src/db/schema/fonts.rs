use super::{created_at, optional_reference, plain, required_reference, Column, CopyRule, Table};

pub const TABLES: &[Table] = &[
    Table {
        name: "font_families",
        columns: &[
            plain("id", "TEXT PRIMARY KEY"),
            optional_reference("account_id", "users", "TEXT REFERENCES users(id) ON DELETE CASCADE"),
            plain("family", "TEXT NOT NULL"),
            Column { name: "source", definition: "TEXT NOT NULL DEFAULT 'upload'", copy: CopyRule::DefaultWhenNull("'upload'") },
            plain("created_by", "TEXT"),
            created_at("created_at"),
        ],
        constraints: &[],
    },
    Table {
        name: "font_files",
        columns: &[
            plain("id", "TEXT PRIMARY KEY"),
            required_reference("family_id", "font_families", "TEXT NOT NULL REFERENCES font_families(id) ON DELETE CASCADE"),
            plain("file_name", "TEXT NOT NULL"),
            Column { name: "weight", definition: "{integer} NOT NULL DEFAULT 400", copy: CopyRule::DefaultWhenNull("400") },
            Column { name: "style", definition: "TEXT NOT NULL DEFAULT 'normal'", copy: CopyRule::DefaultWhenNull("'normal'") },
            Column { name: "stretch", definition: "{integer} NOT NULL DEFAULT 1000", copy: CopyRule::DefaultWhenNull("1000") },
            plain("data", "{blob} NOT NULL"),
            Column { name: "size_bytes", definition: "{integer} NOT NULL DEFAULT 0", copy: CopyRule::DefaultWhenNull("0") },
            plain("storage_key", "TEXT"),
            created_at("created_at"),
        ],
        constraints: &[],
    },
];
