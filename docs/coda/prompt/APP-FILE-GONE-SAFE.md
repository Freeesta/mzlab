Read docs/coda/BRIEF.md.

# APP-FILE-GONE-SAFE: an open file that shrinks or disappears never ends the app

**Goal.** A data file that is truncated, replaced or whose disk goes away (USB stick, network share, instrument software still writing) while the app has it memory-mapped gives a translated error on that file only. The app, the other files and the work on screen survive.

**Why.** Desktop study (`docs/studies/DESKTOP_UX_STUDY.md`): `crates/mzlab-desktop/src/mapped.rs` maps files read-only and its SAFETY note accepts "an I/O fault of this process" (SIGBUS on macOS and Linux, an access violation on Windows). Lab files often sit on shares and removable disks. This is the only finding of the study that loses work.

**Read first.** `mapped.rs` (the only `unsafe`), who holds a `Mapped` (`engine.rs`, `natives.rs`, `idxbuild.rs`, `conv_run.rs`), `store.rs` (`Store::list` already sees a changed size and date), `docs/agenti/rust-desktop.md`, the CLI's readers (same risk if they map).

**Scope.**
- First reproduce in a test on Linux: map a synthetic mzML, truncate it from another handle, read past the new end. Record what happens today.
- Choose the smallest safe design and say why in the PR: (a) check size and date before each engine request and re-map or refuse (cheap, covers truncation between requests but not during one); (b) read through `pread` instead of a map for files on removable or network volumes; (c) a guarded read that turns the fault into an error. Measure the cost of the chosen one on TIC, XIC and index build with a synthetic 1 GB file; no slowdown over 3 % on a local disk.
- The error is an `err.*` key with the file name; the row of the file in the side list shows it; the other files keep working.
- Same protection in `mzlab-cli` where it maps files; exit code and JSON error pinned in a test.

**Done means.** Tests: truncated during use, deleted, replaced by a shorter file, each ends in the error and the process lives (Linux in CI; state what could not be tried on macOS and Windows). Timings in the PR body. `python3 tools/pre_pr.py` green.

**Out of scope.** Recovering data from a damaged file; watching folders for changes.

**Follow-ups.** Closing step of the brief.
