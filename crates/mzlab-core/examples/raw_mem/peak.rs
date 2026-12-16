//! Memory marks of the `raw_times` example: the kernel's resident size and high-water mark, the reset of the mark between phases, and `--only PHASE`.
//! Linux only for the reset; elsewhere the mark stays whole-run.
use std::sync::OnceLock;

static ONLY: OnceLock<Option<String>> = OnceLock::new();

/// Sets the phase named after `--only` (none: every phase runs).
pub fn set_only(phase: Option<String>) {
    let _ = ONLY.set(phase);
}

/// `--only idx|one|scratch|desktop` runs one index phase per process, so its peak is not the one of earlier phases still held by the allocator.
pub fn want(phase: &str) -> bool {
    ONLY.get()
        .and_then(|o| o.as_deref())
        .is_none_or(|o| o == phase)
}

fn status_mb(key: &str) -> f64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with(key))
                .and_then(|l| l.split_whitespace().nth(1)?.parse::<f64>().ok())
        })
        .map_or(f64::NAN, |kb| kb / 1024.0)
}

/// Peak resident size since the last reset.
pub fn peak_rss_mb() -> f64 {
    status_mb("VmHWM:")
}

/// Resident size now.
pub fn rss_mb() -> f64 {
    status_mb("VmRSS:")
}

/// Sets the high-water mark to the current size, so the next `line` reports the peak of its own phase.
pub fn reset_peak() {
    let _ = std::fs::write("/proc/self/clear_refs", "5");
}
