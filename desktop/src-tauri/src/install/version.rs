/// Parses `aapt dump badging <apk>` output for the `versionCode='N'` field
/// on the `package:` line.
pub fn apk_version_code_from_badging(output: &str) -> Option<u32> {
    let line = output.lines().find(|l| l.starts_with("package:"))?;
    let after = line.split("versionCode='").nth(1)?;
    let (code, _) = after.split_once('\'')?;
    code.parse().ok()
}

/// Parses `adb -s SERIAL shell dumpsys package <package>` output for the
/// `versionCode=N` field. Returns None if the package isn't installed
/// (dumpsys prints nothing useful / an empty section for an unknown pkg).
pub fn installed_version_code_from_dumpsys(output: &str) -> Option<u32> {
    let line = output.lines().find(|l| l.trim_start().starts_with("versionCode="))?;
    let after = line.trim_start().strip_prefix("versionCode=")?;
    let code = after.split_whitespace().next()?;
    code.parse().ok()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallAction {
    Install,
    Update,
    Skip,
}

/// Decides what to do given the installed versionCode (None = not
/// installed) and the bundled APK's versionCode.
pub fn decide_action(installed: Option<u32>, bundled: u32) -> InstallAction {
    match installed {
        None => InstallAction::Install,
        Some(v) if v == bundled => InstallAction::Skip,
        Some(_) => InstallAction::Update,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_version_code_from_aapt_badging() {
        let output = "package: name='com.opensmartdeck' versionCode='3' versionName='0.3.0' platformBuildVersionName='16'\n\
                       sdkVersion:'16'\n";
        assert_eq!(apk_version_code_from_badging(output), Some(3));
    }

    #[test]
    fn parses_version_code_from_dumpsys() {
        let output = "Packages:\n  Package [com.opensmartdeck] (abc123):\n    versionCode=2 minSdk=16 targetSdk=28\n    versionName=0.2.0\n";
        assert_eq!(installed_version_code_from_dumpsys(output), Some(2));
    }

    #[test]
    fn dumpsys_of_unknown_package_yields_none() {
        assert_eq!(installed_version_code_from_dumpsys("Unable to find package: com.opensmartdeck\n"), None);
    }

    #[test]
    fn decide_action_table() {
        assert_eq!(decide_action(None, 3), InstallAction::Install);
        assert_eq!(decide_action(Some(2), 3), InstallAction::Update);
        assert_eq!(decide_action(Some(3), 3), InstallAction::Skip);
    }
}
