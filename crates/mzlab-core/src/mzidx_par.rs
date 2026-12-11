//! The scan table and pass 1 of the `.mzidx` of one vendor sample with the scans decoded on several threads (INDEX-RANGES-PARALLEL): each thread opens
//! its own reader (a reader does not cross threads) and decodes runs of `RUN` scans with their row extras; this thread takes them back in scan order and
//! does what the serial build does (`mzidx_reader::rows_before`), so the table, the groups, the spill file and the `.mzidx` are the same bytes.
//! A scan whose decoding fails or changes what the worker's reader counts as lost is decoded again here, by the caller's reader, as the serial build does.

use crate::error::Result;
use crate::readers::{Format, Reader};
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use threads::rows_before;

/// The readers of the other threads: `open` makes a reader of the same file set, wrapped as the caller's own (centroids included), on the thread
/// that uses it; `decoders` of them (0: the serial build). Besides them the build takes the caller's thread and one for the rows.
pub struct Par<'f> {
    pub open: &'f (dyn Fn() -> Result<Box<dyn Reader>> + Sync),
    pub decoders: usize,
}

/// Fewest threads that make the build faster: with one decoder the three threads only hand the scans to one another (measured, `docs/agenti/measurements-speed.md`).
pub const MIN_THREADS: usize = 4;

/// Threads asked for by the caller (`mzlab-cli file index --threads`); 0: the cores of the machine.
static THREADS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Sets the threads the next builds of this process take (`decoders`); 0 gives back the cores of the machine.
pub fn set_threads(n: usize) {
    THREADS.store(n, std::sync::atomic::Ordering::Relaxed);
}

/// The decoders of a build on this machine: `decoders_for` the threads asked (`set_threads`), else its cores.
pub fn decoders() -> usize {
    let asked = THREADS.load(std::sync::atomic::Ordering::Relaxed);
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    decoders_for(if asked > 0 { asked } else { cores })
}

/// The decoders for a build given `threads` (`budget_auto::native_threads`, `--threads`): all but the caller's and the rows' thread, none below `MIN_THREADS`.
pub fn decoders_for(threads: usize) -> usize {
    if threads >= MIN_THREADS {
        threads - 2
    } else {
        0
    }
}

/// True for the formats whose reader gives the same scan whatever it decoded before (no state a scan changes but the damaged ones, which
/// `losses` shows): the Thermo `.raw`. Others (a `.wiff` watches its scans) keep the serial build.
pub fn decodes_alone(f: Format) -> bool {
    matches!(f, Format::ThermoRaw)
}

/// The threads: native builds only (the browser has none, and the `.wasm` modules do not carry this code).
#[cfg(not(target_arch = "wasm32"))]
mod threads;
