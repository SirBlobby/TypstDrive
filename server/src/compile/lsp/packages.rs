use std::collections::HashSet;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::compile::lsp::{is_safe_name, write_files};
use crate::compile::lsp::documents::OpenDocuments;
use crate::compile::world::LOCAL_PACKAGE_NAMESPACE;
use crate::packages::imports::{imported_packages, load_imported, PackageFiles};
use crate::AppState;

const MAX_LOOKUPS: usize = 200;

type PackageSpec = (String, String);

pub struct LspPackages {
    state: AppState,
    account_id: String,
    package_path: PathBuf,
    documents: OpenDocuments,
    looked_up: HashSet<PackageSpec>,
}

fn package_spec(key: &str) -> Option<PackageSpec> {
    key.split_once(':').map(|(name, version)| (name.to_string(), version.to_string()))
}

fn is_full_version(version: &str) -> bool {
    let parts: Vec<&str> = version.split('.').collect();
    parts.len() == 3 && parts.iter().all(|part| !part.is_empty() && part.chars().all(|character| character.is_ascii_digit()))
}

pub fn write_packages(package_path: &Path, packages: PackageFiles) {
    for (key, package_files) in packages {
        let Some((name, version)) = key.split_once(':') else {
            continue;
        };
        if !is_safe_name(name) || !is_safe_name(version) || name.contains('/') || version.contains('/') {
            continue;
        }
        write_files(&package_path.join(LOCAL_PACKAGE_NAMESPACE).join(name).join(version), package_files);
    }
}

impl LspPackages {
    pub fn new(state: AppState, account_id: String, package_path: PathBuf, loaded_keys: Vec<String>) -> Self {
        Self {
            state,
            account_id,
            package_path,
            documents: OpenDocuments::default(),
            looked_up: loaded_keys.iter().filter_map(|key| package_spec(key)).collect(),
        }
    }

    pub async fn load_new_imports(&mut self, message: &str) {
        let Ok(value) = serde_json::from_str::<Value>(message) else {
            return;
        };
        let Some(text) = self.documents.apply(&value) else {
            return;
        };
        let new_imports: HashSet<PackageSpec> = imported_packages(text)
            .into_iter()
            .filter(|(_, version)| is_full_version(version))
            .filter(|spec| !self.looked_up.contains(spec))
            .collect();
        if new_imports.is_empty() || self.looked_up.len() >= MAX_LOOKUPS {
            return;
        }

        let import_texts: Vec<String> = new_imports
            .iter()
            .map(|(name, version)| format!("@{LOCAL_PACKAGE_NAMESPACE}/{name}:{version}"))
            .collect();
        self.looked_up.extend(new_imports);
        let import_refs: Vec<&str> = import_texts.iter().map(String::as_str).collect();
        let packages = load_imported(&self.state, &self.account_id, &import_refs).await;
        self.looked_up.extend(packages.keys().filter_map(|key| package_spec(key)));
        write_packages(&self.package_path, packages);
    }
}
