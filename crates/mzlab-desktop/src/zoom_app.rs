//! Interface zoom of the window: the command `ui_zoom` (keys of the page on Windows and Linux, the View menu and its keys on macOS),
//! the level kept in the data folder of the app and applied at the start. WebKit and WebView2 scale text and charts together
//! (devicePixelRatio follows, so the canvases stay sharp). The site never gets this: there the browser zoom does the job.

use super::data_dir;
use mzlab_desktop::zoom_level;
use tauri::{AppHandle, WebviewWindow};

fn file(app: &AppHandle) -> Option<std::path::PathBuf> {
    data_dir(app).ok().map(|d| d.join("zoom.txt"))
}

fn saved(app: &AppHandle) -> f64 {
    file(app)
        .and_then(|f| std::fs::read_to_string(f).ok())
        .map_or(1.0, |t| zoom_level::parse(&t))
}

/// Once the window exists: applies the saved level and, on macOS, the View menu.
pub fn start(app: &tauri::App, win: &WebviewWindow) -> Result<(), Box<dyn std::error::Error>> {
    let z = saved(app.handle());
    if z != 1.0 {
        let _ = win.set_zoom(z);
    }
    #[cfg(target_os = "macos")]
    mac_menu(app)?;
    Ok(())
}

/// `"in"`, `"out"` or `"reset"`; returns the new level.
pub fn apply(app: &AppHandle, win: &WebviewWindow, action: &str) -> f64 {
    let z = zoom_level::next(saved(app), action);
    if win.set_zoom(z).is_ok() {
        if let Some(f) = file(app) {
            let _ = std::fs::write(f, z.to_string());
        }
    }
    z
}

#[tauri::command]
pub fn ui_zoom(app: AppHandle, window: WebviewWindow, action: String) -> f64 {
    apply(&app, &window, &action)
}

/// macOS: the View menu of the system bar gets Zoom In / Zoom Out / Actual Size on Cmd + «=», «-», «0».
#[cfg(target_os = "macos")]
fn mac_menu(app: &tauri::App) -> tauri::Result<()> {
    use tauri::menu::{Menu, MenuItem, MenuItemKind, PredefinedMenuItem};
    let h = app.handle();
    let menu = Menu::default(h)?;
    let items = [
        MenuItem::with_id(h, "zoom-in", "Zoom In", true, Some("CmdOrCtrl+="))?,
        MenuItem::with_id(h, "zoom-out", "Zoom Out", true, Some("CmdOrCtrl+-"))?,
        MenuItem::with_id(h, "zoom-reset", "Actual Size", true, Some("CmdOrCtrl+0"))?,
    ];
    for it in menu.items()? {
        if let MenuItemKind::Submenu(s) = it {
            if s.text()? == "View" {
                s.prepend(&PredefinedMenuItem::separator(h)?)?;
                for m in items.iter().rev() {
                    s.prepend(m)?;
                }
            }
        }
    }
    app.set_menu(menu)?;
    Ok(())
}

/// Menu clicks (only the macOS menu has any).
pub fn on_menu(app: &AppHandle, event: tauri::menu::MenuEvent) {
    use tauri::Manager;
    let action = match event.id().as_ref() {
        "zoom-in" => "in",
        "zoom-out" => "out",
        "zoom-reset" => "reset",
        _ => return,
    };
    if let Some(w) = app.get_webview_window("main") {
        apply(app, &w, action);
    }
}
