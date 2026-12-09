Read docs/coda/BRIEF.md.

# APP-SAVE-FEEDBACK: every export says where the file went

**Goal.** After any export in the app (figure, table, report, drawing, mzML) a short line says "Saved <name> in <folder>" with "Show in folder", which opens the system file manager with the file selected. No export ends in silence, none fails silently.

**Why.** Desktop study (`docs/studies/DESKTOP_UX_STUDY.md`). Most exports are `<a download>` blobs (`mzlab/web/ordine.js`, `export-pezzi.js`); only "Download mzML" uses the system save dialog (`save_mzml` in `main.rs`). What a webview does with a blob download differs per system (Downloads folder with or without a prompt, or nothing) and was never checked in the real window.

**Read first.** `ordine.js`, `export-pezzi.js`, `azioni.js` (download actions), `crates/mzlab-desktop/src/main.rs` (`save_mzml`, `save_mzml_folder`), `shim/desktop-shim.js` (`MZLAB_SAVE_MZML`), `startup.rs`, Tauri's download handler of `WebviewWindowBuilder` in the pinned version, `docs/agenti/export-data.md`.

**Scope.**
- First try on Linux (`e2e_window.py`): export a figure; where does the file go, does the page learn it? Write the per-system table, marking macOS and Windows as untried.
- One path for all exports in the app: a download handler in Rust that lets the download go to the user's Downloads folder (never overwriting: `name (2).png`), and emits started / finished / failed with the final path to Rust only; the page gets the file name and folder name and shows the line through the existing notice component, with `lang/` keys.
- "Show in folder" is a command that reveals the path (opener plugin if APP-EXTERNAL-LINKS added it, else the smallest own call).
- A failed write (disk full, no permission) is an `err.*` message with the reason.
- Holding Alt (Option) while clicking an export asks where to save with the system dialog, starting in the last folder used. The plain click keeps today's one-click behaviour.

**Done means.** Unit tests of the non-overwriting name and of the events; `e2e_window.py` step: export, the line appears, the file exists. `python3 tools/pre_pr.py` green. App-only window behaviour: no `.wasm` or CLI leg (state it in the PR body).

**Out of scope.** A setting for the export folder; changing what is exported; the site.

**Follow-ups.** Closing step of the brief.
