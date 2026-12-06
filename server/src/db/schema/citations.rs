use super::{Column, CopyRule, Table, plain, created_at, optional_reference, required_reference};

pub const TABLES: &[Table] = &[
    Table {
        name: "zotero_accounts",
        columns: &[
            required_reference("user_id", "users", "TEXT PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE"),
            plain("zotero_user_id", "TEXT NOT NULL"),
            plain("username", "TEXT NOT NULL"),
            plain("api_key_sealed", "TEXT NOT NULL"),
            created_at("created_at"),
        ],
        constraints: &[],
    },
    Table {
        name: "citation_syncs",
        columns: &[
            plain("id", "TEXT PRIMARY KEY"),
            optional_reference("document_id", "documents", "TEXT REFERENCES documents(id) ON DELETE CASCADE"),
            optional_reference("project_id", "projects", "TEXT REFERENCES projects(id) ON DELETE CASCADE"),
            required_reference("created_by", "users", "TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE"),
            plain("library_id", "TEXT NOT NULL"),
            plain("library_name", "TEXT NOT NULL"),
            plain("collection_key", "TEXT"),
            plain("collection_name", "TEXT"),
            plain("file_name", "TEXT NOT NULL"),
            Column { name: "item_count", definition: "{integer} NOT NULL DEFAULT 0", copy: CopyRule::DefaultWhenNull("0") },
            plain("last_synced_at", "TEXT"),
            created_at("created_at"),
            Column { name: "source", definition: "TEXT NOT NULL DEFAULT 'zotero'", copy: CopyRule::DefaultWhenNull("'zotero'") },
        ],
        constraints: &["UNIQUE (document_id, file_name)", "UNIQUE (project_id, file_name)"],
    },
    Table {
        name: "reference_items",
        columns: &[
            plain("id", "TEXT PRIMARY KEY"),
            required_reference("account_id", "users", "TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE"),
            plain("citation_key", "TEXT NOT NULL"),
            plain("csl", "TEXT NOT NULL"),
            Column { name: "source", definition: "TEXT NOT NULL DEFAULT 'manual'", copy: CopyRule::DefaultWhenNull("'manual'") },
            plain("zotero_library", "TEXT"),
            plain("zotero_key", "TEXT"),
            plain("zotero_version", "{integer}"),
            plain("created_by", "TEXT"),
            created_at("created_at"),
            plain("updated_at", "TEXT"),
        ],
        constraints: &["UNIQUE (account_id, citation_key)"],
    },
    Table {
        name: "reference_collections",
        columns: &[
            plain("id", "TEXT PRIMARY KEY"),
            required_reference("account_id", "users", "TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE"),
            plain("name", "TEXT NOT NULL"),
            created_at("created_at"),
        ],
        constraints: &[],
    },
    Table {
        name: "reference_collection_items",
        columns: &[
            required_reference("collection_id", "reference_collections", "TEXT NOT NULL REFERENCES reference_collections(id) ON DELETE CASCADE"),
            required_reference("item_id", "reference_items", "TEXT NOT NULL REFERENCES reference_items(id) ON DELETE CASCADE"),
        ],
        constraints: &["PRIMARY KEY (collection_id, item_id)"],
    },
];
