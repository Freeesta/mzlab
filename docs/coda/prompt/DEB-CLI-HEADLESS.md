Read docs/coda/BRIEF.md.

# DEB-CLI-HEADLESS: `mzlab cli` from the `.deb` works on a server without a desktop

**Goal.** From the Linux `.deb`, `mzlab cli ...` exits 127 on a headless server because the binary links `libwebkit2gtk-4.1`. Prudent option (declare it in the PR): ship the plain `mzlab-cli` binary inside the same package and make `mzlab cli` hand over to it when the GUI libraries are missing. Found by the external CLI audit of December 2026 (PR 4371).

**Read first.** `crates/mzlab-desktop/src/cli_mode.rs`, `crates/mzlab-desktop/tauri.conf.json`, `docs/download-app.md`, the desktop build area file named by `docs/agenti/INDICE.md`.

**Done means.** a CI step installs the `.deb` in a container without GTK and runs `mzlab cli commands --json`; `DOWNLOAD.md` says it. `python3 tools/pre_pr.py` green.

**Out of scope.** macOS and Windows packages.

**Follow-ups.** Closing step of the brief.
