//! Start check of the real window, for CI on Linux, Windows and macOS (no WebDriver reaches the WKWebView of macOS): with MZLAB_SMOKE=<report file>
//! the page is polled until its engine is up and the file given on the command line is open with its TIC drawn; the app then writes the report and
//! quits, 0 ok and 1 failed (a load failure shown for 10 s, or no success before MZLAB_SMOKE_TIMEOUT seconds, default 180). Driver: tests/e2e_smoke.py.
//! Without the variable nothing here runs and `smoke_report` does nothing.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager, WebviewWindow};

/// The same conditions as tests/e2e_window.py: engine ready, one file in the side list (plus the group's box) with nothing pending, its TIC drawn.
/// Called with `final = true` once the time is over, so the page reports its state instead of waiting.
const PROBE: &str = r#"(final => {
  if (window.__smoke) return;
  const ready = typeof E !== 'undefined' && typeof window.upload === 'function' && !!window.MZLAB_RUST && !!document.querySelector('#drop');
  const list = document.querySelector('#flst');
  const opened = ready && document.querySelectorAll('#flst input[type=checkbox]').length > 1 && E.pending.length === 0
    && !!document.querySelector('.pnl.chrom canvas') && !list.innerText.includes('%') && E.panels.some(q => q.type === 'chrom' && q._a && q._a.ymax > 0);
  const failed = window.qqFailed || null;
  if (failed) window.__smokeFail = window.__smokeFail || Date.now();
  if (!opened && !final && !(failed && Date.now() - window.__smokeFail > 10000)) return;
  window.__smoke = 1;
  const state = { failed: failed && String(failed), ready, opened, rust: !!window.MZLAB_RUST, url: location.href, ms: Math.round(performance.now()),
    storage: !!(navigator.storage && navigator.storage.getDirectory), list: list ? list.innerText.slice(0, 300) : null };
  window.__TAURI__.core.invoke('smoke_report', { ok: opened, state });
})"#;

static DONE: AtomicBool = AtomicBool::new(false);

fn report_file() -> Option<PathBuf> {
    std::env::var_os("MZLAB_SMOKE")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

/// Polls the page once a second; a page that never answers is reported by the app itself.
pub fn start(win: &WebviewWindow) {
    if report_file().is_none() {
        return;
    }
    let secs = std::env::var("MZLAB_SMOKE_TIMEOUT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(180);
    let win = win.clone();
    std::thread::spawn(move || {
        let t0 = Instant::now();
        while t0.elapsed() < Duration::from_secs(secs) {
            let _ = win.eval(format!("{PROBE}(false)"));
            std::thread::sleep(Duration::from_secs(1));
        }
        let _ = win.eval(format!("{PROBE}(true)"));
        std::thread::sleep(Duration::from_secs(10));
        finish(
            win.app_handle(),
            false,
            serde_json::json!({ "failed": "the page never answered the probe" }),
        );
    });
}

/// The page's answer to the probe.
#[tauri::command]
pub fn smoke_report(app: AppHandle, ok: bool, state: serde_json::Value) {
    if report_file().is_some() {
        finish(&app, ok, state);
    }
}

fn finish(app: &AppHandle, ok: bool, state: serde_json::Value) {
    let Some(path) = report_file() else { return };
    if DONE.swap(true, Ordering::SeqCst) {
        return;
    }
    let body = serde_json::json!({ "ok": ok, "state": state });
    if let Err(e) = std::fs::write(&path, body.to_string()) {
        eprintln!(
            "mzlab: the smoke report {} could not be written: {e}",
            path.display()
        );
    }
    app.exit(if ok { 0 } else { 1 });
}
