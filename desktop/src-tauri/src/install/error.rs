#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstallErrorKind {
    OlderSdk,
    InsufficientStorage,
    VersionDowngrade,
    Unknown(String),
}

/// Maps `adb install` stderr/stdout to a specific, user-facing error kind
/// instead of a generic failure (per design section 7, step 4).
pub fn map_install_error(output: &str) -> InstallErrorKind {
    if output.contains("INSTALL_FAILED_OLDER_SDK") {
        InstallErrorKind::OlderSdk
    } else if output.contains("INSTALL_FAILED_INSUFFICIENT_STORAGE") {
        InstallErrorKind::InsufficientStorage
    } else if output.contains("INSTALL_FAILED_VERSION_DOWNGRADE") {
        InstallErrorKind::VersionDowngrade
    } else {
        InstallErrorKind::Unknown(output.trim().to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_known_failure_codes() {
        assert_eq!(
            map_install_error("Failure [INSTALL_FAILED_OLDER_SDK]"),
            InstallErrorKind::OlderSdk
        );
        assert_eq!(
            map_install_error("Failure [INSTALL_FAILED_INSUFFICIENT_STORAGE]"),
            InstallErrorKind::InsufficientStorage
        );
        assert_eq!(
            map_install_error("Failure [INSTALL_FAILED_VERSION_DOWNGRADE]"),
            InstallErrorKind::VersionDowngrade
        );
    }

    #[test]
    fn unrecognized_failure_is_unknown_with_raw_text_preserved() {
        let result = map_install_error("Failure [SOMETHING_NEW]");
        assert_eq!(result, InstallErrorKind::Unknown("Failure [SOMETHING_NEW]".to_string()));
    }
}
