//! Feeds `job_signal` (feature `app`): every 250 ms it reads the jobs of `busy.rs` and sets the progress and the attention request of the main window.
//! The thread is Rust only, so a throttled page does not stop it. Known fractions: the alignment of mzFinder; other jobs show as indeterminate.

use std::sync::Arc;
use std::time::{Duration, Instant};

use mzlab_desktop::job_signal::{self, Bar, Look, Signal, Sink};
use mzlab_desktop::State;
use tauri::window::{ProgressBarState, ProgressBarStatus};
use tauri::{AppHandle, Manager, UserAttentionType};

struct Win(tauri::WebviewWindow);

impl Sink for Win {
    fn bar(&mut self, bar: Bar) {
        let (status, progress) = match bar {
            Bar::None => (ProgressBarStatus::None, None),
            Bar::Indeterminate => (ProgressBarStatus::Indeterminate, None),
            Bar::Percent(p) => (ProgressBarStatus::Normal, Some(u64::from(p))),
            Bar::Error => (ProgressBarStatus::Error, Some(100)),
        };
        let _ = self.0.set_progress_bar(ProgressBarState {
            status: Some(status),
            progress,
        });
    }
    fn attention(&mut self) {
        let _ = self
            .0
            .request_user_attention(Some(UserAttentionType::Informational));
    }
}

pub fn start(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        let (t0, mut signal) = (Instant::now(), Signal::default());
        loop {
            std::thread::sleep(Duration::from_millis(job_signal::EVERY_MS));
            let (Some(win), Some(st)) = (
                app.get_webview_window("main"),
                app.try_state::<Arc<State>>(),
            ) else {
                continue;
            };
            // the job count first, then the events: a job that ends in between still has its failure or cancel in the events we take
            let jobs = st.busy_jobs().total();
            let (cancelled, failed) = job_signal::take_events();
            let known: Vec<f64> = st.known_fractions();
            let look = Look {
                now_ms: t0.elapsed().as_millis() as u64,
                jobs,
                known: &known,
                focused: win.is_focused().unwrap_or(true),
                cancelled,
                failed,
            };
            signal.step(&look, &mut Win(win));
        }
    });
}
