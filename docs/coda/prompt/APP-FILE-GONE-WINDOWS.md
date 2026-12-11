Read docs/coda/BRIEF.md.

# APP-FILE-GONE-WINDOWS: a lost disk under a mapped file does not end the app on Windows

**Goal.** On Windows a data file on a USB stick or a network share that disappears while the app reads it gives `err.file.gone` for that file; the app and the other files survive, as on macOS and Linux.

**Why.** APP-FILE-GONE-SAFE covered Unix with a SIGBUS guard (`crates/mzlab-desktop/src/mapped_guard.rs`). On Windows the read raises the structured exception `EXCEPTION_IN_PAGE_ERROR`, which ends the process; zero pages cannot be swapped into a file view there.

**Scope.**
- First reproduce on the Windows runner: map a file on a virtual disk (VHD mounted in the job, or a subst/share that is then removed) and read it after the disk is detached. Record the exit code.
- Choose and state the smallest design: (a) files on removable or remote volumes (`GetDriveTypeW`) are read with positioned reads behind the same `ReadAt` instead of a map, local fixed disks keep the map; or (b) a vectored exception handler that marks the map and resumes after the faulting instruction is NOT acceptable (it cannot be done safely in Rust); so (a) unless a better safe way is shown.
- The direct `bytes()` users (`engine.rs` open, `idxbuild.rs`) need the whole slice: for a non-local file they read it through the positioned reader or copy it within the memory budget (`ram.rs`); say what was chosen and its cost.
- Same key `err.file.gone {name}`; the Unix behaviour does not change.

**Read first.** `mapped.rs`, `mapped_guard.rs`, `tests/mapped_gone.rs`, who uses `Mapped` (`rpc.rs` `MapAt`, `engine.rs`, `idxbuild.rs`, `natives.rs`), the Windows job of `.github/workflows/desktop.yml`.

**Done means.** A Windows CI test that detaches the disk and sees the error with the process alive; timings of TIC, XIC and index build for a synthetic file on a local disk unchanged within 3 %; `python3 tools/pre_pr.py` green. App-only (the site and CLI do not map files).

**Out of scope.** Unix; recovering data; watching for the disk to come back.

**Follow-ups.** Closing step of the brief.
