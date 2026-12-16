//! What the app icon shows about long jobs: progress on the Dock / taskbar icon while a batch runs, one request for attention when it ends out of sight.
//! Pure rules over the job count of `busy.rs`; `job_signal_app.rs` feeds it and turns the actions into window calls. No system banners (owner, 9 Dec 2026).

use std::sync::atomic::{AtomicBool, Ordering};

/// A batch shorter than this ends without a sign: the user was most likely still looking at the window (HIG: one sign per event, nothing for quick work).
pub const LONG_MS: u64 = 10_000;
/// The icon is updated at most four times a second.
pub const EVERY_MS: u64 = 250;

/// What the icon shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bar {
    None,
    Indeterminate,
    /// 0..=100
    Percent(u8),
    Error,
}

/// The window the signal goes to (a fake one in the tests).
pub trait Sink {
    fn bar(&mut self, bar: Bar);
    /// One informational request (one Dock bounce, one taskbar flash).
    fn attention(&mut self);
}

static CANCELLED: AtomicBool = AtomicBool::new(false);
static FAILED: AtomicBool = AtomicBool::new(false);

/// Lib tests that read or raise the two flags above hold this, so none of them sees another's events.
#[cfg(test)]
pub(crate) static EVENTS: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// The user stopped queued work: the batch ends without a sign.
pub fn note_cancel() {
    CANCELLED.store(true, Ordering::SeqCst);
}

/// A job ended with an error: the bar shows the error state until the window is focused.
pub fn note_failure() {
    FAILED.store(true, Ordering::SeqCst);
}

/// Whether an error of a job is a failure for the icon: a build stopped by «Cancel» is not (`note_cancel` covers it).
pub fn is_failure(e: &mzlab_core::Error) -> bool {
    e.key != "err.load.cancelled"
}

/// Notes the end of a job that failed: index builds, Flow runs and feature runs call it with their result.
pub fn note_result<T>(r: &Result<T, mzlab_core::Error>) {
    if r.as_ref().is_err_and(is_failure) {
        note_failure();
    }
}

/// What happened since the last look: `(cancelled, failed)`.
pub fn take_events() -> (bool, bool) {
    (
        CANCELLED.swap(false, Ordering::SeqCst),
        FAILED.swap(false, Ordering::SeqCst),
    )
}

/// One look at the world, every tick of the watcher.
pub struct Look<'a> {
    pub now_ms: u64,
    pub jobs: usize,
    /// fractions (0..=1) of the jobs that know theirs; several are averaged
    pub known: &'a [f64],
    pub focused: bool,
    pub cancelled: bool,
    pub failed: bool,
}

#[derive(Default)]
pub struct Signal {
    since: Option<u64>,
    cancelled: bool,
    error: bool,
    shown: Option<Bar>,
    last_set: Option<u64>,
}

impl Signal {
    fn show<S: Sink>(&mut self, sink: &mut S, bar: Bar, now: u64, force: bool) {
        if self.shown == Some(bar)
            || (!force
                && self
                    .last_set
                    .is_some_and(|t| now.saturating_sub(t) < EVERY_MS))
        {
            return;
        }
        sink.bar(bar);
        self.shown = Some(bar);
        self.last_set = Some(now);
    }

    pub fn step<S: Sink>(&mut self, l: &Look, sink: &mut S) {
        // an error stays until the user looks at the window, across later batches; a failure that arrives while idle counts too
        self.error |= l.failed;
        if l.focused {
            self.error = false;
        }
        if l.jobs > 0 {
            self.since.get_or_insert(l.now_ms);
            self.cancelled |= l.cancelled;
            let bar = if l.known.is_empty() {
                Bar::Indeterminate
            } else {
                let mean = l.known.iter().sum::<f64>() / l.known.len() as f64;
                Bar::Percent((mean.clamp(0.0, 1.0) * 100.0).round() as u8)
            };
            self.show(sink, bar, l.now_ms, false);
            return;
        }
        let rest = if self.error { Bar::Error } else { Bar::None };
        if let Some(since) = self.since.take() {
            let cancelled = self.cancelled || l.cancelled;
            let long = l.now_ms.saturating_sub(since) >= LONG_MS;
            self.show(sink, rest, l.now_ms, true);
            if long && !l.focused && !cancelled {
                sink.attention();
            }
            self.cancelled = false;
            return;
        }
        if self.shown != Some(rest) {
            self.show(sink, rest, l.now_ms, true);
        }
    }
}
