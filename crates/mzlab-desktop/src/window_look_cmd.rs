//! Window side of `window_look`: the saved colour and theme go into the builder, so the first frame already has the page's colours; the page
//! sends the colour it shows whenever its theme changes (`shim/desktop-shim.js`), and the window and the file follow.

use mzlab_desktop::window_look as wl;
use std::path::Path;
use tauri::window::Color;
use tauri::{App, AppHandle, Manager, Theme, WebviewWindow, WebviewWindowBuilder};

/// The builder with the kept look; with none kept (first start) it stays as it was.
pub fn apply<'a>(
    win: WebviewWindowBuilder<'a, tauri::Wry, App>,
    dir: Option<&Path>,
) -> WebviewWindowBuilder<'a, tauri::Wry, App> {
    let Some(look) = dir.and_then(wl::read) else {
        return win;
    };
    let [r, g, b] = look.rgb;
    win.background_color(Color(r, g, b, 255))
        .theme(Some(theme(look.dark)))
}

fn theme(dark: bool) -> Theme {
    if dark {
        Theme::Dark
    } else {
        Theme::Light
    }
}

/// The page's background colour (CSS, as computed): kept for the next start and applied to the window now. An unreadable colour changes nothing.
#[tauri::command]
pub fn window_look(app: AppHandle, win: WebviewWindow, css: String) -> Result<(), String> {
    let Some(look) = wl::parse(&css) else {
        return Ok(());
    };
    if let Some(d) = mzlab_desktop::portable::settings_dir(app.path().app_data_dir().ok()) {
        let _ = wl::write(&d, &look);
    }
    let [r, g, b] = look.rgb;
    win.set_background_color(Some(Color(r, g, b, 255)))
        .map_err(|e| e.to_string())?;
    win.set_theme(Some(theme(look.dark)))
        .map_err(|e| e.to_string())
}
