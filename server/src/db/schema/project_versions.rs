use super::{Column, CopyRule, Table, plain, created_at, required_reference};

pub const TABLES: &[Table] = &[
    Table {
        name: "project_versions",
        columns: &[
            plain("id", "TEXT PRIMARY KEY"),
            required_reference("project_id", "projects", "TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE"),
            required_reference("user_id", "users", "TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE"),
            created_at("created_at"),
            plain("updated_at", "TEXT"),
            Column { name: "kind", definition: "TEXT NOT NULL DEFAULT 'manual'", copy: CopyRule::DefaultWhenNull("'manual'") },
            plain("label", "TEXT"),
            plain("editor_ids", "TEXT"),
            plain("entrypoint", "TEXT NOT NULL"),
            plain("fingerprint", "TEXT NOT NULL"),
        ],
        constraints: &[],
    },
    Table {
        name: "project_version_blobs",
        columns: &[
            plain("id", "TEXT PRIMARY KEY"),
            required_reference("project_id", "projects", "TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE"),
            plain("content", "{blob}"),
        ],
        constraints: &[],
    },
    Table {
        name: "project_version_files",
        columns: &[
            plain("id", "TEXT PRIMARY KEY"),
            required_reference("version_id", "project_versions", "TEXT NOT NULL REFERENCES project_versions(id) ON DELETE CASCADE"),
            plain("path", "TEXT NOT NULL"),
            Column { name: "kind", definition: "TEXT NOT NULL DEFAULT 'text'", copy: CopyRule::DefaultWhenNull("'text'") },
            Column { name: "mime_type", definition: "TEXT NOT NULL DEFAULT 'text/plain'", copy: CopyRule::DefaultWhenNull("'text/plain'") },
            required_reference("blob_id", "project_version_blobs", "TEXT NOT NULL REFERENCES project_version_blobs(id) ON DELETE CASCADE"),
        ],
        constraints: &["UNIQUE (version_id, path)"],
    },
];
