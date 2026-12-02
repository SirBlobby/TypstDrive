use std::collections::HashSet;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::compile::lsp::{is_safe_name, write_files};
use crate::compile::lsp::documents::OpenDocuments;
use crate::packages::imports::{imported_packages, load_packages, PackageFiles, PackageImport};
use crate::AppState;

const MAX_LOOKUPS: usize = 200;

pub struct LspPackages {
    state: AppState,
    account_id: String,
    package_path: PathBuf,
    documents: OpenDocuments,
    looked_up: HashSet<PackageImport>,
}

fn is_full_version(version: &str) -> bool {
    let parts: Vec<&str> = version.split('.').collect();
    parts.len() == 3 && parts.iter().all(|part| !part.is_empty() && part.chars().all(|character| character.is_ascii_digit()))
}

pub fn write_packages(package_path: &Path, packages: PackageFiles) {
    for (key, package_files) in packages {
        let Some(package) = PackageImport::from_key(&key) else {
            continue;
        };
        let folders = [&package.namespace, &package.name, &package.version];
        if folders.iter().any(|folder| !is_safe_name(folder) || folder.contains('/')) {
            continue;
        }
        write_files(&package_path.join(&package.namespace).join(&package.name).join(&package.version), package_files);
    }
}

impl LspPackages {
    pub fn new(state: AppState, account_id: String, package_path: PathBuf, loaded_keys: Vec<String>) -> Self {
        Self {
            state,
            account_id,
            package_path,
            documents: OpenDocuments::default(),
            looked_up: loaded_keys.iter().filter_map(|key| PackageImport::from_key(key)).collect(),
        }
    }

    pub async fn load_new_imports(&mut self, message: &str) {
        let Ok(value) = serde_json::from_str::<Value>(message) else {
            return;
        };
        let Some(text) = self.documents.apply(&value) else {
            return;
        };
        let new_imports: HashSet<PackageImport> = imported_packages(text)
            .into_iter()
            .filter(|package| is_full_version(&package.version))
            .filter(|package| !self.looked_up.contains(package))
            .collect();
        if new_imports.is_empty() || self.looked_up.len() >= MAX_LOOKUPS {
            return;
        }

        self.looked_up.extend(new_imports.iter().cloned());
        let packages = load_packages(&self.state, &self.account_id, new_imports.into_iter().collect()).await;
        self.looked_up.extend(packages.keys().filter_map(|key| PackageImport::from_key(key)));
        write_packages(&self.package_path, packages);
    }
}
