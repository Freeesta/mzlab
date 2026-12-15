//! The watcher of the awake hold (feature `app`): once a second it counts the jobs of `busy.rs` and lets `awake::Awake` take or drop the system hold.
//! The thread lives as long as the app (a Windows hold belongs to its thread); every change goes to the update log, the record of automatic choices.

use std::sync::Arc;
use std::time::Duration;

use mzlab_desktop::awake::{self, Change};
use mzlab_desktop::{selfupdate, State};
use tauri::{AppHandle, Manager};

#[path = "job_signal_app.rs"]
mod job_signal_app;

pub fn start(app: &AppHandle) {
    job_signal_app::start(app);
    let app = app.clone();
    std::thread::spawn(move || {
        let mut awake = awake::system();
        loop {
            std::thread::sleep(Duration::from_secs(1));
            let jobs = app
                .try_state::<Arc<State>>()
                .map_or(0, |s| s.busy_jobs().total());
            let line = match awake.step(jobs) {
                Some(Change::Taken) => "awake: system sleep held while jobs run",
                Some(Change::Refused) => "awake: the system refused the sleep hold",
                Some(Change::Released) => "awake: system sleep hold released",
                None => continue,
            };
            if let Some(d) = super::selfupdate_app::dir(&app) {
                selfupdate::log(&d, line);
            }
        }
    });
}
