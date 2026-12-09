Read docs/coda/BRIEF.md.

# APP-QUIT-JOBS: ask before closing the app while a job is running

**Goal.** Closing the window, Cmd+Q or the menu while a conversion, a feature-table run, a Flow run or a chunked export is running asks «A job is still running. Quit and lose it?» with Quit / Keep working. Nothing running = no question.

**Why.** Owner (9 Dec 2026): the app must handle unsaved work well. The Draw case is done (`quit_guard.rs`, `disegno-pulito.js`); a running job lost at close is the next case.

**Read first.** `crates/mzlab-desktop/src/quit_guard.rs` (the hold of `ExitRequested` and the `quit-requested` event), `disegno-pulito.js` `mount` (the page side), `busy.rs` (the jobs an update already waits for), `conv_queue.rs`, `flow_live.rs`.

**Scope.**
- Reuse `quit_guard.rs`: one guard with several reasons (drawing, job). Do not add a second exit hook.
- The question is a `choiceBox` (`memoria-avviso.js`), texts through `lang/` keys; the busy state comes from the engine counter, not from the page.
- Site: the browser `beforeunload` prompt while a job runs (same reason list).

**Done means.** Rust unit test of the hold rule with two reasons; node test with a fake Tauri as `tests/disegno_pulito_quit_node.mjs`; e2e of the dialog. `python3 tools/pre_pr.py` green.

**Out of scope.** Stopping or resuming the job; unsaved tables (APP-QUIT-RESULTS).

**Follow-ups.** Closing step of the brief.
