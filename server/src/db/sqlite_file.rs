use std::path::{Path, PathBuf};

const OLD_FILE_NAME: &str = "typstdrive.db";
const NEW_FILE_NAME: &str = "typserif.db";
const COMPANION_SUFFIXES: &[&str] = &["", "-wal", "-shm", "-journal"];

fn sqlite_path(database_url: &str) -> Option<PathBuf> {
    let rest = database_url.strip_prefix("sqlite://").or_else(|| database_url.strip_prefix("sqlite:"))?;
    let path = rest.split('?').next()?;
    if path.is_empty() || path == ":memory:" {
        return None;
    }
    Some(PathBuf::from(path))
}

fn old_path_for(new_path: &Path) -> Option<PathBuf> {
    (new_path.file_name()? == NEW_FILE_NAME).then(|| new_path.with_file_name(OLD_FILE_NAME))
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

pub fn move_old_database(database_url: &str) {
    let Some(new_path) = sqlite_path(database_url) else {
        return;
    };
    let Some(old_path) = old_path_for(&new_path) else {
        return;
    };
    if new_path.exists() || !old_path.exists() {
        return;
    }
    for suffix in COMPANION_SUFFIXES {
        let from = with_suffix(&old_path, suffix);
        if !from.exists() {
            continue;
        }
        let to = with_suffix(&new_path, suffix);
        match std::fs::rename(&from, &to) {
            Ok(()) => tracing::info!("Moved {} to {}", from.display(), to.display()),
            Err(error) => panic!("Could not move {} to {}: {error}", from.display(), to.display()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_path_from_sqlite_urls() {
        assert_eq!(sqlite_path("sqlite:///data/typserif.db?mode=rwc"), Some(PathBuf::from("/data/typserif.db")));
        assert_eq!(sqlite_path("sqlite:typserif.db"), Some(PathBuf::from("typserif.db")));
        assert_eq!(sqlite_path("sqlite::memory:"), None);
        assert_eq!(sqlite_path("postgres://localhost/typserif"), None);
    }

    #[test]
    fn only_moves_into_the_new_file_name() {
        assert_eq!(old_path_for(Path::new("/data/typserif.db")), Some(PathBuf::from("/data/typstdrive.db")));
        assert_eq!(old_path_for(Path::new("/data/other.db")), None);
    }

    #[test]
    fn moves_the_database_and_its_companion_files() {
        let folder = std::env::temp_dir().join(format!("typserif-move-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("typstdrive.db"), b"main").unwrap();
        std::fs::write(folder.join("typstdrive.db-wal"), b"wal").unwrap();

        move_old_database(&format!("sqlite://{}/typserif.db?mode=rwc", folder.display()));

        assert_eq!(std::fs::read(folder.join("typserif.db")).unwrap(), b"main");
        assert_eq!(std::fs::read(folder.join("typserif.db-wal")).unwrap(), b"wal");
        assert!(!folder.join("typstdrive.db").exists());
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn leaves_an_existing_new_database_alone() {
        let folder = std::env::temp_dir().join(format!("typserif-keep-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("typstdrive.db"), b"old").unwrap();
        std::fs::write(folder.join("typserif.db"), b"new").unwrap();

        move_old_database(&format!("sqlite://{}/typserif.db", folder.display()));

        assert_eq!(std::fs::read(folder.join("typserif.db")).unwrap(), b"new");
        assert!(folder.join("typstdrive.db").exists());
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
