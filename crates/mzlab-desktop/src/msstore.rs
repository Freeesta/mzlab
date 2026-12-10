//! Microsoft Store installs: the same `mzlab.exe` as the NSIS installer, packed as an MSIX (`tools/store_msix.py`) that Microsoft signs.
//! Windows starts a packaged app with a package identity; there the Store installs every new version, so the binary self-update, the
//! update of the web part and the «new version» notices stay off (Store policy: one source of updates). Detected at run time, so the
//! exe stays byte-identical in both installers.

/// `GetCurrentPackageFullName` answers ERROR_INSUFFICIENT_BUFFER to a null buffer only when the process has a package identity
/// (APPMODEL_ERROR_NO_PACKAGE, 15700, otherwise); any other answer counts as «not the Store».
pub fn packaged_from(rc: i32) -> bool {
    rc == 122
}

/// True in the app installed from the Microsoft Store (an MSIX with package identity).
#[cfg(windows)]
pub fn store_install() -> bool {
    unsafe extern "system" {
        fn GetCurrentPackageFullName(len: *mut u32, name: *mut u16) -> i32;
    }
    let mut len = 0u32;
    // SAFETY: a null buffer with length 0 only asks for the needed length
    packaged_from(unsafe { GetCurrentPackageFullName(&mut len, std::ptr::null_mut()) })
}

/// Only Windows has Store installs.
#[cfg(not(windows))]
pub fn store_install() -> bool {
    false
}

/// What the update commands answer in a Store install: the page shows «updates come from the Microsoft Store» on request, nothing otherwise.
pub const STORE_STATUS: &str = r#"{"status":"store"}"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_insufficient_buffer_means_packaged() {
        assert!(packaged_from(122));
        assert!(!packaged_from(15700));
        assert!(!packaged_from(0));
        assert!(!packaged_from(87));
    }

    #[cfg(not(windows))]
    #[test]
    fn never_store_outside_windows() {
        assert!(!store_install());
    }
}
