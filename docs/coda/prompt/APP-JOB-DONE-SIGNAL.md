Read docs/coda/BRIEF.md.

# APP-JOB-DONE-SIGNAL: progress on the Dock and taskbar icon, a sign when a job ends

**Goal.** A long job shows its progress on the app icon (Dock on macOS, taskbar on Windows, launcher on Linux where supported). When it ends while the app is not in front, the icon asks for attention once (one Dock bounce, a taskbar flash). In front, nothing happens beyond the page's own message.

**Why.** Desktop study (`docs/studies/DESKTOP_UX_STUDY.md`). Conversions and feature runs take minutes; users switch to another program and have no sign. HIG Notifications: one sign per event, nothing when the app is in front, errors are alerts in the window. Tauri offers a window progress bar and `request_user_attention` (Informational: one bounce / flash); neither needs a permission prompt.

**Read first.** `crates/mzlab-desktop/src/busy.rs`, `conv_queue.rs` (`conv_list`), `feat_progress.rs`, `flow_progress.rs`, `idxbuild.rs`, the page's progress (`mzlab/web/avanzamento.js`, `conversione.js`), `capabilities/default.json`, the Tauri window API of the pinned version (progress bar states, user attention).

**Scope.**
- Rust side, one place: a small aggregator fed by the jobs `busy.rs` knows (fraction done when known, else indeterminate; several jobs = the mean of known fractions). It sets the window progress at most 4 times a second and clears it when no job runs; an error state when the last job failed, cleared on focus.
- Attention: only for jobs that ran longer than 10 s, only if the window is not focused at the end, once per batch (a queue of 20 conversions is one sign at the end). Cancelled by the user = no sign.
- The threshold is a constant with its reason; no setting.
- Works without the page (the page may be throttled).

**Done means.** Unit tests of the aggregator and of the attention rule (focused, short job, batch, cancel) with a fake window; a line per system in the PR body on what was seen or not tried. `python3 tools/pre_pr.py` green. App-only window behaviour: no `.wasm` or CLI leg (state it in the PR body).

**Out of scope.** System notification banners (owner, 9 Dec 2026: not for now, the icon sign is enough); sounds; a badge count (HIG: badges count unread notifications only).

**Follow-ups.** Closing step of the brief.
