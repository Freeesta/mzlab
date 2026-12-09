//! Keeps the app alive when a mapped file shrinks or its disk goes away (Unix: the read faults with SIGBUS, which would end the process).
//! Every map registers its address range; the SIGBUS handler puts zero pages under a fault inside a registered range and marks that map
//! as gone, so the read ends and `Mapped::check` turns the result into `err.file.gone`. A fault anywhere else goes to the previous handler.
//! Windows refuses to shrink a mapped file; a lost disk there is not covered (no equivalent page swap).

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed, Ordering::SeqCst};
use std::sync::OnceLock;

/// Maps watched at once; one more is simply not watched (it behaves as before this guard existed).
const SLOTS: usize = 1024;

struct Slot {
    used: AtomicBool,
    start: AtomicUsize,
    len: AtomicUsize,
    gone: AtomicBool,
}

static TABLE: [Slot; SLOTS] = [const {
    Slot {
        used: AtomicBool::new(false),
        start: AtomicUsize::new(0),
        len: AtomicUsize::new(0),
        gone: AtomicBool::new(false),
    }
}; SLOTS];
static PAGE: AtomicUsize = AtomicUsize::new(4096);
/// The handler that was there before ours (Rust's own, for stack overflows).
static OLD: OnceLock<libc::sigaction> = OnceLock::new();

/// The registration of one map; dropped BEFORE the map is unmapped, so a reused address is never taken for it.
pub(crate) struct Guard(usize);

impl Guard {
    #[inline]
    pub(crate) fn gone(&self) -> bool {
        // on the path of every read: a plain load is enough, the flag only ever goes up while the map lives
        TABLE[self.0].gone.load(Relaxed)
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        let s = &TABLE[self.0];
        s.len.store(0, SeqCst);
        s.start.store(0, SeqCst);
        s.gone.store(false, SeqCst);
        s.used.store(false, SeqCst);
    }
}

/// Registers `len` bytes at `start`; `None` when the table is full or the handler could not be installed.
pub(crate) fn watch(start: *const u8, len: usize) -> Option<Guard> {
    if len == 0 || !install() {
        return None;
    }
    let i = TABLE
        .iter()
        .position(|s| s.used.compare_exchange(false, true, SeqCst, SeqCst).is_ok())?;
    let s = &TABLE[i];
    s.gone.store(false, SeqCst);
    s.start.store(start as usize, SeqCst);
    s.len.store(len, SeqCst); // last: the handler takes a slot only once its length is set
    Some(Guard(i))
}

fn install() -> bool {
    OLD.get_or_init(|| {
        // SAFETY: plain libc calls with valid, zeroed structures; the handler below only uses async-signal-safe operations.
        unsafe {
            let page = libc::sysconf(libc::_SC_PAGESIZE);
            if page > 0 {
                PAGE.store(page as usize, SeqCst);
            }
            let mut new: libc::sigaction = std::mem::zeroed();
            new.sa_sigaction = on_bus as *const () as usize;
            // on the alternate stack, as Rust's own handler for stack overflows expects when we pass the signal on
            new.sa_flags = libc::SA_SIGINFO | libc::SA_ONSTACK;
            libc::sigemptyset(&mut new.sa_mask);
            let mut old: libc::sigaction = std::mem::zeroed();
            if libc::sigaction(libc::SIGBUS, &new, &mut old) != 0 {
                old.sa_sigaction = usize::MAX; // marks "not installed"
            }
            old
        }
    })
    .sa_sigaction
        != usize::MAX
}

#[cfg(any(target_os = "linux", target_os = "android"))]
unsafe fn fault_address(info: *mut libc::siginfo_t) -> usize {
    // SAFETY: the kernel gives a valid siginfo to a SA_SIGINFO handler
    unsafe { (*info).si_addr() as usize }
}

#[cfg(not(any(target_os = "linux", target_os = "android")))]
unsafe fn fault_address(info: *mut libc::siginfo_t) -> usize {
    // SAFETY: as above
    unsafe { (*info).si_addr as usize }
}

/// SIGBUS: a fault inside a watched map gets zero pages from the faulting page to the end of the map and the map is marked gone;
/// the interrupted read then goes on. Only atomics and `mmap` are used here (no allocation, no lock).
extern "C" fn on_bus(sig: libc::c_int, info: *mut libc::siginfo_t, ctx: *mut libc::c_void) {
    // SAFETY: `info` comes from the kernel; `mmap` with MAP_FIXED replaces pages only inside a range this crate mapped and still owns
    // (the slot is cleared before the map is dropped).
    unsafe {
        let addr = fault_address(info);
        let page = PAGE.load(SeqCst);
        for s in &TABLE {
            let (len, start) = (s.len.load(SeqCst), s.start.load(SeqCst));
            if len == 0 || addr < start || addr >= start + len {
                continue;
            }
            let from = addr & !(page - 1);
            let end = (start + len).div_ceil(page) * page;
            let p = libc::mmap(
                from as *mut libc::c_void,
                end - from,
                libc::PROT_READ,
                libc::MAP_FIXED | libc::MAP_PRIVATE | libc::MAP_ANON,
                -1,
                0,
            );
            if p != libc::MAP_FAILED {
                s.gone.store(true, SeqCst);
                return;
            }
        }
        // not a watched map: what would have happened without this guard
        match OLD.get() {
            Some(old)
                if old.sa_sigaction != libc::SIG_DFL
                    && old.sa_sigaction != libc::SIG_IGN
                    && old.sa_sigaction != usize::MAX =>
            {
                if old.sa_flags & libc::SA_SIGINFO != 0 {
                    let f: extern "C" fn(libc::c_int, *mut libc::siginfo_t, *mut libc::c_void) =
                        std::mem::transmute(old.sa_sigaction);
                    f(sig, info, ctx);
                } else {
                    let f: extern "C" fn(libc::c_int) = std::mem::transmute(old.sa_sigaction);
                    f(sig);
                }
            }
            _ => {
                // default action: the fault repeats on return and ends the process as it always did
                libc::signal(sig, libc::SIG_DFL);
            }
        }
    }
}
