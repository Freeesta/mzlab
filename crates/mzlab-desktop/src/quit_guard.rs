//! Quit guard: Cmd+Q, the app menu and a last window close all end in `RunEvent::ExitRequested`, which never reaches the page's
//! `onCloseRequested`. While the page holds unsaved work (`quit_guard(true)`) the exit is held and the page is asked (`quit-requested`);
//! its answer «go on» is `quit_confirmed`, then the page destroys the window and the exit goes through. Coded exits (updates) are never held.
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Emitter, Manager, RunEvent};

static GUARD: AtomicBool = AtomicBool::new(false);
static CONFIRMED: AtomicBool = AtomicBool::new(false);

/// The page says whether it holds work that a quit would lose.
#[tauri::command]
pub fn quit_guard(on: bool) {
    GUARD.store(on, Ordering::SeqCst);
}

/// The user chose to leave (saved, or without saving): the next exit is not held.
#[tauri::command]
pub fn quit_confirmed() {
    CONFIRMED.store(true, Ordering::SeqCst);
}

/// `true` = hold this exit and ask the page. Only a user quit (no exit code) with a window left to ask in.
fn must_hold(guard: bool, confirmed: bool, user_quit: bool, windows: usize) -> bool {
    guard && !confirmed && user_quit && windows > 0
}

pub fn run_event(app: &AppHandle, event: &RunEvent) {
    if let RunEvent::ExitRequested { code, api, .. } = event {
        let n = app.webview_windows().len();
        if must_hold(
            GUARD.load(Ordering::SeqCst),
            CONFIRMED.load(Ordering::SeqCst),
            code.is_none(),
            n,
        ) {
            api.prevent_exit();
            let _ = app.emit("quit-requested", ());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::must_hold;
    #[test]
    fn holds_only_a_user_quit_with_unsaved_work() {
        assert!(must_hold(true, false, true, 1));
        assert!(!must_hold(false, false, true, 1), "nothing unsaved");
        assert!(!must_hold(true, true, true, 1), "the user already answered");
        assert!(
            !must_hold(true, false, false, 1),
            "a coded exit (update restart) is never held"
        );
        assert!(!must_hold(true, false, true, 0), "no window left to ask in");
    }
}
