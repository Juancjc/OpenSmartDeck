mod error;
mod version;

pub use error::{map_install_error, InstallErrorKind};
pub use version::{apk_version_code_from_badging, decide_action, installed_version_code_from_dumpsys, InstallAction};
