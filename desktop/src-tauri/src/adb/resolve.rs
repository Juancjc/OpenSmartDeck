use std::path::{Path, PathBuf};

/// Searches each directory in order for a file matching any of `names`.
/// Returns the first match found (first directory wins, then first name).
pub fn find_executable(dirs: impl Iterator<Item = PathBuf>, names: &[&str]) -> Option<PathBuf> {
    for dir in dirs {
        for name in names {
            let candidate = dir.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

fn adb_names() -> &'static [&'static str] {
    &["adb.exe", "adb"]
}

/// Resolution order: PATH -> $ANDROID_HOME/platform-tools -> vendored_dir.
/// Each argument is injected (not read from the real environment) so this
/// function is fully unit-testable; callers pass real env values.
pub fn resolve_adb(path_var: Option<&str>, android_home: Option<&str>, vendored_dir: &Path) -> Option<PathBuf> {
    if let Some(path_var) = path_var {
        let path_dirs = std::env::split_paths(path_var);
        if let Some(found) = find_executable(path_dirs, adb_names()) {
            return Some(found);
        }
    }

    if let Some(home) = android_home {
        let platform_tools = PathBuf::from(home).join("platform-tools");
        if let Some(found) = find_executable(std::iter::once(platform_tools), adb_names()) {
            return Some(found);
        }
    }

    find_executable(std::iter::once(vendored_dir.to_path_buf()), adb_names())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    fn make_fake_adb(dir: &Path) -> PathBuf {
        let path = dir.join("adb.exe");
        fs::write(&path, b"fake").unwrap();
        path
    }

    #[test]
    fn finds_adb_on_path_first() {
        let path_dir = tempdir().unwrap();
        let home_dir = tempdir().unwrap();
        make_fake_adb(path_dir.path());
        fs::create_dir_all(home_dir.path().join("platform-tools")).unwrap();
        make_fake_adb(&home_dir.path().join("platform-tools"));

        let path_var = path_dir.path().to_string_lossy().to_string();
        let home_var = home_dir.path().to_string_lossy().to_string();
        let vendored = tempdir().unwrap();

        let found = resolve_adb(Some(&path_var), Some(&home_var), vendored.path()).unwrap();
        assert_eq!(found, path_dir.path().join("adb.exe"));
    }

    #[test]
    fn falls_back_to_android_home_when_not_on_path() {
        let path_dir = tempdir().unwrap(); // empty, no adb here
        let home_dir = tempdir().unwrap();
        fs::create_dir_all(home_dir.path().join("platform-tools")).unwrap();
        make_fake_adb(&home_dir.path().join("platform-tools"));

        let path_var = path_dir.path().to_string_lossy().to_string();
        let home_var = home_dir.path().to_string_lossy().to_string();
        let vendored = tempdir().unwrap();

        let found = resolve_adb(Some(&path_var), Some(&home_var), vendored.path()).unwrap();
        assert_eq!(found, home_dir.path().join("platform-tools").join("adb.exe"));
    }

    #[test]
    fn falls_back_to_vendored_when_path_and_home_empty() {
        let path_dir = tempdir().unwrap();
        let vendored = tempdir().unwrap();
        make_fake_adb(vendored.path());

        let path_var = path_dir.path().to_string_lossy().to_string();

        let found = resolve_adb(Some(&path_var), None, vendored.path()).unwrap();
        assert_eq!(found, vendored.path().join("adb.exe"));
    }

    #[test]
    fn returns_none_when_nowhere_found() {
        let path_dir = tempdir().unwrap();
        let vendored = tempdir().unwrap();
        let path_var = path_dir.path().to_string_lossy().to_string();

        assert!(resolve_adb(Some(&path_var), None, vendored.path()).is_none());
    }
}
