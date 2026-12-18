//! Portable mode (PORTABLE-DATA-DIR): with a `portable` marker file beside the program, or `MZLAB_PORTABLE=1`, settings, the recent
//! list, self-update files and the engine cache live in `data/` beside it, so a USB stick carries them. Pure rules, no window system.

use std::path::{Path, PathBuf};

/// Name of the marker file that turns portable mode on.
pub const MARKER: &str = "portable";
/// Folder beside the program with a fixed WebView2 runtime (optional, Windows).
pub const RUNTIME: &str = "webview2";
/// Folder beside the program that holds everything in portable mode.
pub const DATA: &str = "data";

/// The folder that holds the program: the AppImage file's folder on Linux, the folder of the `.app` bundle on macOS, else the exe's folder.
pub fn home_of(exe: &Path, appimage: Option<&Path>) -> Option<PathBuf> {
    if let Some(dir) = appimage.and_then(Path::parent) {
        return Some(dir.to_path_buf());
    }
    let dir = exe.parent()?;
    let mut up = dir.ancestors();
    let in_bundle = dir.ends_with("Contents/MacOS");
    // Contents/MacOS -> Contents -> Foo.app -> its folder
    if in_bundle {
        return up.nth(3).map(Path::to_path_buf);
    }
    Some(dir.to_path_buf())
}

/// The data folder in portable mode, `None` in the installed mode. `flag` is the value of `MZLAB_PORTABLE`: "1" forces it on, "0" off.
pub fn data_root(home: &Path, flag: Option<&str>) -> Option<PathBuf> {
    let on = match flag {
        Some("1") => true,
        Some("0") => false,
        _ => home.join(MARKER).is_file(),
    };
    on.then(|| home.join(DATA))
}

/// The portable data folder of this process, if any.
pub fn active() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let appimage = std::env::var_os("APPIMAGE").map(PathBuf::from);
    let home = home_of(&exe, appimage.as_deref())?;
    data_root(&home, std::env::var("MZLAB_PORTABLE").ok().as_deref())
}

/// Folder of a fixed WebView2 runtime beside the program (Windows PCs without the system one), only in portable mode.
pub fn runtime() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let home = home_of(&exe, None)?;
    data_root(&home, std::env::var("MZLAB_PORTABLE").ok().as_deref())?;
    let d = home.join(RUNTIME);
    d.is_dir().then_some(d)
}

/// Where the settings go: the portable folder (made on the way) or the system's one given by `system`.
pub fn settings_dir(system: Option<PathBuf>) -> Option<PathBuf> {
    pick(active(), system, |d| std::fs::create_dir_all(d).is_ok())
}

/// Where the engine cache goes: `cache/` inside the portable folder, else the system's cache folder.
pub fn cache_dir(system: Option<PathBuf>) -> Option<PathBuf> {
    pick(active().map(|d| d.join("cache")), system, |d| {
        std::fs::create_dir_all(d).is_ok()
    })
}

fn pick(
    portable: Option<PathBuf>,
    system: Option<PathBuf>,
    make: impl Fn(&Path) -> bool,
) -> Option<PathBuf> {
    match portable {
        // a stick that cannot be written (read-only) must not send the settings to the PC: say nothing, use the system folder
        Some(d) if make(&d) => Some(d),
        _ => system,
    }
}

#[cfg(test)]
#[path = "portable_tests.rs"]
mod tests;
