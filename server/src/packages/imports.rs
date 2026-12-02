use std::collections::{HashMap, HashSet};

use crate::compile::compiler::ProjectInput;
use crate::db::sql;
use crate::AppState;

const IMPORT_START: &str = "\"@";
const OUTSIDE_NAMESPACES: &[&str] = &["preview", "local"];
const MAX_PACKAGES: usize = 50;

pub type PackageFiles = HashMap<String, HashMap<String, Vec<u8>>>;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PackageImport {
    pub namespace: String,
    pub name: String,
    pub version: String,
}

impl PackageImport {
    pub fn new(namespace: &str, name: &str, version: &str) -> Self {
        Self { namespace: namespace.to_string(), name: name.to_string(), version: version.to_string() }
    }

    pub fn key(&self) -> String {
        format!("{}/{}:{}", self.namespace, self.name, self.version)
    }

    pub fn from_key(key: &str) -> Option<Self> {
        let (namespace, rest) = key.split_once('/')?;
        let (name, version) = rest.split_once(':')?;
        let is_complete = !namespace.is_empty() && !name.is_empty() && !version.is_empty();
        is_complete.then(|| Self::new(namespace, name, version))
    }
}

fn is_name_character(character: char) -> bool {
    character.is_alphanumeric() || matches!(character, '-' | '_')
}

fn is_package_character(character: char) -> bool {
    is_name_character(character) || matches!(character, '.' | ':')
}

pub fn imported_packages(source: &str) -> Vec<PackageImport> {
    let mut found = Vec::new();
    for (start, _) in source.match_indices(IMPORT_START) {
        let rest = &source[start + IMPORT_START.len()..];
        let Some((namespace, package)) = rest.split_once('/') else {
            continue;
        };
        if !namespace.chars().all(is_name_character) || OUTSIDE_NAMESPACES.contains(&namespace) {
            continue;
        }
        let end = package.find(|character: char| !is_package_character(character)).unwrap_or(package.len());
        found.extend(PackageImport::from_key(&format!("{namespace}/{}", &package[..end])));
    }
    found
}

fn typst_sources<'a>(files: impl Iterator<Item = (&'a String, &'a Vec<u8>)>) -> Vec<&'a str> {
    files
        .filter(|(path, _)| path.ends_with(".typ"))
        .filter_map(|(_, data)| std::str::from_utf8(data).ok())
        .collect()
}

pub async fn visible_version_id(state: &AppState, account_id: &str, package: &PackageImport) -> Option<String> {
    sqlx::query_as::<_, (String,)>(sql(
        "SELECT v.id \
         FROM package_versions v \
         JOIN packages p ON p.id = v.package_id \
         LEFT JOIN package_handles h ON h.account_id = p.owner_id \
         WHERE (p.namespace = $1 OR h.handle = $2) AND p.name = $3 AND v.version = $4 \
         AND (p.visibility = 'public' OR p.owner_id = $5 \
         OR EXISTS (SELECT 1 FROM package_members m WHERE m.package_id = p.id AND m.user_id = $6) \
         OR EXISTS (SELECT 1 FROM package_teams t WHERE t.package_id = p.id AND (t.team_id = $7 \
         OR t.team_id IN (SELECT tm.team_id FROM team_members tm WHERE tm.user_id = $8))))",
    ))
    .bind(&package.namespace)
    .bind(&package.namespace)
    .bind(&package.name)
    .bind(&package.version)
    .bind(account_id)
    .bind(account_id)
    .bind(account_id)
    .bind(account_id)
    .fetch_optional(&state.db)
    .await
    .ok()
    .flatten()
    .map(|(version_id,)| version_id)
}

pub async fn load_version(state: &AppState, account_id: &str, package: &PackageImport) -> Option<HashMap<String, Vec<u8>>> {
    let version_id = visible_version_id(state, account_id, package).await?;
    let rows = sqlx::query_as::<_, (String, Vec<u8>)>(sql("SELECT path, data FROM package_files WHERE version_id = $1"))
        .bind(&version_id)
        .fetch_all(&state.db)
        .await
        .ok()?;
    (!rows.is_empty()).then(|| rows.into_iter().collect())
}

pub async fn load_packages(state: &AppState, account_id: &str, mut pending: Vec<PackageImport>) -> PackageFiles {
    let mut packages = PackageFiles::new();
    let mut seen = HashSet::new();
    while let Some(package) = pending.pop() {
        if seen.len() >= MAX_PACKAGES || !seen.insert(package.clone()) {
            continue;
        }
        let Some(files) = load_version(state, account_id, &package).await else {
            continue;
        };
        for source in typst_sources(files.iter()) {
            pending.extend(imported_packages(source));
        }
        packages.insert(package.key(), files);
    }
    packages
}

pub async fn load_imported(state: &AppState, account_id: &str, sources: &[&str]) -> PackageFiles {
    load_packages(state, account_id, sources.iter().flat_map(|source| imported_packages(source)).collect()).await
}

pub fn reader_account(owner_id: &str, role: crate::sharing::access::AccessRole, user_id: &Option<String>) -> String {
    if role == crate::sharing::access::AccessRole::Owner {
        owner_id.to_string()
    } else {
        user_id.clone().unwrap_or_default()
    }
}

pub async fn attach_imported(state: &AppState, input: &mut ProjectInput, account_id: &str) {
    let sources = typst_sources(input.files.iter());
    let packages = load_imported(state, account_id, &sources).await;
    input.packages.extend(packages);
}

#[cfg(test)]
mod tests {
    use super::{imported_packages, PackageImport};

    #[test]
    fn finds_server_imports() {
        let source = "#import \"@oskar/thesis:1.0.0\": *\n#import \"@preview/cetz:0.3.0\"\n#include \"@typstdrive/other:1.2.0/lib.typ\"";
        assert_eq!(
            imported_packages(source),
            vec![PackageImport::new("oskar", "thesis", "1.0.0"), PackageImport::new("typstdrive", "other", "1.2.0")]
        );
    }

    #[test]
    fn ignores_incomplete_specs_and_other_text() {
        assert!(imported_packages("\"@typstdrive/ \" \"@oskar/name\" \"@oskar/:1.0.0\" ana@example.com/a:1").is_empty());
    }
}
