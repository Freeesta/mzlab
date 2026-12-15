//! Webview glue of `export_saved` (feature `app`): the download handler and the command that shows the last saved file in the file manager.

use mzlab_desktop::export_saved as ex;
use tauri::{webview::DownloadEvent, App, Emitter, Manager, WebviewWindowBuilder, Wry};

/// Lets every download go to the Downloads folder under a free name and tells the page when it ended.
pub fn hook<'a>(win: WebviewWindowBuilder<'a, Wry, App>) -> WebviewWindowBuilder<'a, Wry, App> {
    win.on_download(|webview, event| {
        match event {
            DownloadEvent::Requested { destination, .. } => {
                let suggested = destination
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                if let Ok(dir) = webview.app_handle().path().download_dir() {
                    *destination = ex::destination(&dir, &suggested);
                }
            }
            DownloadEvent::Finished { path, success, .. } => {
                if let Some(p) = path {
                    if success {
                        ex::remember(&p);
                    }
                    let _ = webview.emit("export-saved", ex::payload(&p, success));
                }
            }
            _ => {}
        }
        true
    })
}

/// Shows the last saved export in the system's file manager.
#[tauri::command]
pub fn export_reveal() -> Result<(), String> {
    let p = ex::last().ok_or("nothing saved yet")?;
    let (prog, args) = ex::reveal_command(&p);
    std::process::Command::new(prog)
        .args(args)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}
