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

/// The user stopped queued work: the batch ends without a sign.
pub fn note_cancel() {
    CANCELLED.store(true, Ordering::SeqCst);
}

/// A job ended with an error: the bar shows the error state until the window is focused.
pub fn note_failure() {
    FAILED.store(true, Ordering::SeqCst);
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
    failed: bool,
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
        if l.jobs > 0 {
            self.since.get_or_insert(l.now_ms);
            self.cancelled |= l.cancelled;
            self.failed |= l.failed;
            let bar = if l.known.is_empty() {
                Bar::Indeterminate
            } else {
                let mean = l.known.iter().sum::<f64>() / l.known.len() as f64;
                Bar::Percent((mean.clamp(0.0, 1.0) * 100.0).round() as u8)
            };
            self.show(sink, bar, l.now_ms, false);
            return;
        }
        if let Some(since) = self.since.take() {
            let failed = self.failed || l.failed;
            let cancelled = self.cancelled || l.cancelled;
            let long = l.now_ms.saturating_sub(since) >= LONG_MS;
            let bar = if failed && !l.focused {
                Bar::Error
            } else {
                Bar::None
            };
            self.show(sink, bar, l.now_ms, true);
            if long && !l.focused && !cancelled {
                sink.attention();
            }
            self.cancelled = false;
            self.failed = false;
            return;
        }
        // idle: an error mark goes away once the user looks at the window
        if self.shown == Some(Bar::Error) && l.focused {
            self.show(sink, Bar::None, l.now_ms, true);
        }
    }
}
