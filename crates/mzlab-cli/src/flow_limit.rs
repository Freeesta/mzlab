//! `--max-runtime` of `flow run`: a time limit that never cuts a step. Once the limit has passed, a job that has not started ends with `err.cli.timeout`
//! instead of running (the ones running finish whole); a rerun takes the finished steps from the cache. The clock is injected, so tests never sleep.

use std::sync::Arc;
use std::time::Instant;

use mzlab_core::error::Error;
use mzlab_core::flow::Run;

use crate::Outcome;

pub(crate) const KEY: &str = "err.cli.timeout";

/// Seconds since a fixed start.
pub(crate) type Clock = Arc<dyn Fn() -> f64 + Send + Sync>;

/// The clock of a real run.
pub(crate) fn wall() -> Clock {
    #[cfg(test)]
    if let Some(c) = tests::CLOCK.with(|c| c.borrow().clone()) {
        return c;
    }
    let t0 = Instant::now();
    Arc::new(move || t0.elapsed().as_secs_f64())
}

/// A limit in seconds on a clock, counted from the moment it was made.
pub(crate) struct Limit {
    secs: f64,
    start: f64,
    clock: Clock,
}

impl Limit {
    pub(crate) fn new(secs: f64, clock: Clock) -> Limit {
        Limit {
            secs,
            start: clock(),
            clock,
        }
    }

    fn elapsed(&self) -> f64 {
        (self.clock)() - self.start
    }

    /// The error of a job that is not started because the time is up; None while there is time.
    pub(crate) fn expired(&self) -> Option<Error> {
        let at = self.elapsed();
        (at >= self.secs).then(|| {
            Error::new(KEY)
                .with("elapsed_s", format!("{at:.1}"))
                .with("limit_s", self.secs)
        })
    }
}

/// `90s`, `20m`, `2h` (a number, decimals allowed, and the unit) in seconds.
pub(crate) fn parse(text: &str) -> Result<f64, String> {
    let bad = || format!("--max-runtime {text}: expected a number and a unit, as 90s, 20m or 2h");
    let (n, unit) = text.split_at(text.len().saturating_sub(1));
    let k = match unit {
        "s" => 1.0,
        "m" => 60.0,
        "h" => 3600.0,
        _ => return Err(bad()),
    };
    n.parse::<f64>()
        .ok()
        .filter(|n| n.is_finite() && *n > 0.0)
        .map(|n| n * k)
        .ok_or_else(bad)
}

/// What the stop left: the steps whose jobs were not started (`left`, with those that wait for them) and the steps done.
pub(crate) struct Stopped {
    pub limit_s: f64,
    pub elapsed_s: f64,
    pub done: usize,
    pub left: usize,
}

/// `Some` when a job of `run` was refused by the limit and no step failed for another reason (a real failure keeps its exit code).
pub(crate) fn stopped(run: &Run) -> Option<Stopped> {
    let timed =
        |a: &&mzlab_core::flow::Activity| a.error.as_ref().is_some_and(|e| e.error_key == KEY);
    let first = run.activities.iter().find(timed)?;
    let e = first.error.as_ref()?;
    let get = |k: &str| {
        e.params
            .iter()
            .find(|(n, _)| n == k)
            .and_then(|(_, v)| v.parse::<f64>().ok())
            .unwrap_or(0.0)
    };
    let left = run.activities.iter().filter(timed).count() + run.skipped.len();
    Some(Stopped {
        limit_s: get("limit_s"),
        elapsed_s: get("elapsed_s"),
        done: run.activities.iter().filter(|a| a.error.is_none()).count(),
        left,
    })
}

/// Turns the outcome of a run into the stop of the limit when that is the only reason it failed: exit 9 and the message; a real failure keeps its code.
pub(crate) fn finish(run: &Run, o: &mut Outcome, out: &std::path::Path) {
    let only_timed = run
        .activities
        .iter()
        .filter_map(|a| a.error.as_ref())
        .all(|e| e.error_key == KEY);
    if let Some(stop) = stopped(run).filter(|_| o.code == 1 && only_timed) {
        o.code = crate::exit::TIMEOUT;
        o.stderr = message(&stop, out);
    }
}

/// The last lines on stderr of a stopped run.
pub(crate) fn message(s: &Stopped, out: &std::path::Path) -> String {
    format!(
        "stopped: --max-runtime {} s reached after {:.1} s; {} steps done, {} left\nhint: run the same command again to resume; the finished steps are in {}\n",
        s.limit_s,
        s.elapsed_s,
        s.done,
        s.left,
        out.display()
    )
}

/// The `stopped` member of `flowrun/1` (written only when the limit stopped the run).
pub(crate) fn json(s: &Stopped) -> String {
    format!(
        ",\"stopped\":{{\"reason\":\"max_runtime\",\"limit_s\":{},\"elapsed_s\":{:.1},\"done\":{},\"left\":{}}}",
        s.limit_s, s.elapsed_s, s.done, s.left
    )
}

#[cfg(test)]
#[path = "flow_limit_tests.rs"]
mod tests;
