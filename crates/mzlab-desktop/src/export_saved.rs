//! Where an export of the page lands in the app and how the page is told. Every export is a blob `<a download>`; the app lets it go to the Downloads folder
//! under a name that never overwrites (`name (2).png`), then tells the page the file name and the folder name (not the path) and keeps the path for «Show in folder».
//! Pure rules here; the webview glue is in `export_saved_app.rs`.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Destinations handed to the webview, by download URL, until the download ends (macOS gives no path when it ends; Linux and Windows none on failure).
static PENDING: Mutex<Vec<(String, PathBuf)>> = Mutex::new(Vec::new());
/// The files saved, newest last, each with the number the page got: «Show in folder» names its own file. Only the last 32 are kept.
static SAVED: Mutex<Vec<(u64, PathBuf)>> = Mutex::new(Vec::new());

/// Notes where the download `url` will be written.
pub fn begin(url: &str, dest: &Path) {
    let mut p = PENDING.lock().unwrap_or_else(|e| e.into_inner());
    p.retain(|(u, _)| u != url);
    p.push((url.to_string(), dest.to_path_buf()));
}

/// The destination noted for `url` (taken out), else the path the webview reported.
pub fn take(url: &str, reported: Option<PathBuf>) -> Option<PathBuf> {
    let mut p = PENDING.lock().unwrap_or_else(|e| e.into_inner());
    let kept = p.iter().position(|(u, _)| u == url).map(|i| p.remove(i).1);
    reported.or(kept)
}

/// A download counts as saved when the webview says so, or (WebKitGTK keeps one failure flag for every later download) when the file is there and not empty.
pub fn saved_ok(success: bool, path: &Path) -> bool {
    success || (cfg!(target_os = "linux") && std::fs::metadata(path).is_ok_and(|m| m.len() > 0))
}

/// Keeps `path` for «Show in folder» and gives its number.
pub fn remember(path: &Path) -> u64 {
    let mut v = SAVED.lock().unwrap_or_else(|e| e.into_inner());
    let id = v.last().map_or(1, |(i, _)| i + 1);
    v.push((id, path.to_path_buf()));
    if v.len() > 32 {
        v.remove(0);
    }
    id
}

pub fn path_of(id: u64) -> Option<PathBuf> {
    let v = SAVED.lock().unwrap_or_else(|e| e.into_inner());
    v.iter().find(|(i, _)| *i == id).map(|(_, p)| p.clone())
}

/// A safe file name from what the webview suggested: no folders, no control characters, never empty.
pub fn clean_name(raw: &str) -> String {
    let base = raw.rsplit(['/', '\\']).next().unwrap_or("");
    let s: String = base.chars().filter(|c| !c.is_control()).collect();
    let s = s.trim().trim_start_matches('.').to_string();
    if s.is_empty() {
        "export".to_string()
    } else {
        s
    }
}

/// `name`, or `stem (2).ext`, `stem (3).ext`... the first that `taken` does not know.
pub fn free_name(name: &str, taken: impl Fn(&str) -> bool) -> String {
    if !taken(name) {
        return name.to_string();
    }
    let (stem, ext) = match name.rfind('.') {
        Some(i) if i > 0 => (&name[..i], &name[i..]),
        _ => (name, ""),
    };
    (2..)
        .map(|n| format!("{stem} ({n}){ext}"))
        .find(|c| !taken(c))
        .unwrap_or_else(|| name.to_string())
}

/// The path an export goes to in `dir`.
pub fn destination(dir: &Path, suggested: &str) -> PathBuf {
    dir.join(free_name(&clean_name(suggested), |n| dir.join(n).exists()))
}

/// What the page is told: `{ok, name, folder}`; `folder` is the name of the folder only.
pub fn payload(path: &Path, ok: bool, id: u64) -> serde_json::Value {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned());
    let folder = path
        .parent()
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().into_owned());
    serde_json::json!({ "ok": ok, "name": name.unwrap_or_default(), "folder": folder.unwrap_or_default(), "id": id })
}

/// The program and arguments that show `path` selected in the system's file manager (Linux: the folder, which has no standard "select").
pub fn reveal_command(path: &Path) -> (&'static str, Vec<String>) {
    let p = path.to_string_lossy().into_owned();
    if cfg!(target_os = "macos") {
        ("/usr/bin/open", vec!["-R".into(), p])
    } else if cfg!(target_os = "windows") {
        ("explorer.exe", vec![format!("/select,{p}")])
    } else {
        let dir = path.parent().unwrap_or(path).to_string_lossy().into_owned();
        ("xdg-open", vec![dir])
    }
}

#[cfg(test)]
#[path = "export_saved_tests.rs"]
mod tests;
