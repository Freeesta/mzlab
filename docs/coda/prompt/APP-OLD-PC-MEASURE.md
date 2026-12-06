Read docs/coda/BRIEF.md.

# APP-OLD-PC-MEASURE: measure the desktop app on an imitated old computer

**Goal.** Run the Linux desktop app (AppImage or `cargo run -p mzlab-desktop --features app`) under xvfb with the limits of `tools/measure_old_pc.py` (2 cores, 4 GB and 2 GB `RLIMIT_DATA`, 4x slower CPU) on synthetic files: open 7 LR files, an XIC, a Flow run; record time and the peak of the app plus its WebKit processes.

**Why.** `docs/agenti/requirements.md` measures only the CLI; the app's webview side is known only from the browser measurements (`measurements-machines.md`).

**Read first.** `docs/agenti/requirements.md`, `docs/agenti/rust-desktop.md`, `tests_e2e/e2e_shim*` (how the app is driven in CI), `tools/measure_old_pc.py`.

**Done means.** A table in `requirements.md` beside the CLI one; a report, never a gate; any step that fails under 4 GB becomes its own row.

**Out of scope.** New CI jobs (keep the CI sober: on demand only).

**Follow-ups.** Closing step of the brief.
