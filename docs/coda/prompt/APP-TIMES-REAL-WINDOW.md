Read docs/coda/BRIEF.md.

# APP-TIMES-REAL-WINDOW: Start and open times of the real window on every OS

**Goal.** The real window was timed only on Linux (`tools/measure_old_pc_app.py`, WebKitGTK: start 2.0 s). Nobody has timed WKWebView (macOS) or WebView2 (Windows), where the page reaches the engine through a custom protocol. Make `crates/mzlab-desktop/tests/e2e_smoke.py` print, on each OS of `desktop.yml`, the time to the ready page, the time to open a set of synthetic files and the engine time inside it, as a report line in the job summary. Not a gate.

**Read first.** `docs/agenti/rust-desktop.md` (`desktop.yml`, protocol), `crates/mzlab-desktop/tests/e2e_smoke.py`, `e2e_window.py`, `docs/agenti/requirements.md`.

**Done means.** (1) The three times in the job summary of Linux, Windows and macOS builds, with synthetic data only. (2) A table in `docs/agenti/requirements.md` with one run per OS. (3) If one OS spends more than twice the engine time outside the engine, a queue row proposes the fix with the evidence (for example Tauri channels in place of the custom protocol).

**Out of scope.** Changing the transport in this PR.

**Follow-ups.** Closing step of the brief.
