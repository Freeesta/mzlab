//! «Install updates when I close mzLab» (feature `app`, off by default): when the app closes with a switch on, a verified download already kept
//! (`selfupdate_pending`) and no job running, the new version is installed. Nothing starts it: the user does, and the old copy then guards it
//! (`selfupdate::guard`, a new version that does not boot goes back). The switch is the file `on-quit` of the update folder, so Rust can read it at close.

use std::path::Path;
use std::sync::Arc;

use mzlab_desktop::selfupdate;
use mzlab_desktop::State;
use tauri::{AppHandle, Manager, RunEvent};

const SWITCH: &str = "on-quit";

pub fn is_on(dir: &Path) -> bool {
    dir.join(SWITCH).exists()
}

/// The switch of the settings: `true` when on.
#[tauri::command]
pub fn selfupdate_quit_get(app: AppHandle) -> String {
    super::selfupdate_app::dir(&app)
        .is_some_and(|d| is_on(&d))
        .to_string()
}

/// Turns the switch on or off; the choice goes to the update log.
#[tauri::command]
pub fn selfupdate_quit_set(app: AppHandle, on: bool) {
    let Some(d) = super::selfupdate_app::dir(&app) else {
        return;
    };
    let _ = std::fs::create_dir_all(&d);
    let _ = if on {
        std::fs::write(d.join(SWITCH), b"1")
    } else {
        std::fs::remove_file(d.join(SWITCH))
    };
    selfupdate::log(
        &d,
        if on {
            "install when the app closes: on"
        } else {
            "install when the app closes: off"
        },
    );
}

/// Called with every run event: on the first request to exit it installs a waiting update, if the switch is on and no job runs.
pub fn run_event(app: &AppHandle, event: &RunEvent) {
    if !matches!(event, RunEvent::ExitRequested { .. }) {
        return;
    }
    let Some(d) = super::selfupdate_app::dir(app).filter(|d| is_on(d)) else {
        return;
    };
    let jobs = app.state::<Arc<State>>().busy_jobs();
    if jobs.total() > 0 {
        selfupdate::log(&d, &format!("closing with {}: no install", jobs.describe()));
        return;
    }
    match tauri::async_runtime::block_on(super::selfupdate_app::install(app, true)) {
        Ok(()) => selfupdate::log(&d, "installed when the app closed"),
        Err(e) => selfupdate::log(&d, &format!("nothing installed at close: {e}")),
    }
}
