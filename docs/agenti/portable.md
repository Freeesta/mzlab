# Portable mode (USB stick)

Part of #5553 (`PORTABLE-DATA-DIR`). Code: `crates/mzlab-desktop/src/portable.rs`.

- On: a file named `portable` beside the program (the `.exe`, the AppImage, or the folder of the `.app`), or `MZLAB_PORTABLE=1`. `MZLAB_PORTABLE=0` forces it off.
- Then settings, `window.json`, `look.json`, `recent.json`, the session, the self-update files and the engine cache live in `data/` beside the program; the web view files go to `data/webview`.
- Self-update is off in portable mode: it would replace the program on the stick. Update by replacing the files.
- A stick that cannot be written falls back to the system folders, so nothing breaks on a locked stick.
- Open parts of #5553: Windows zip with WebView2 inside, Linux/macOS recipes, old-PC path, user page, CI check on a clean runner. Not measurable from the cloud: the "nothing written outside the stick" check needs a real stick.

## Windows zip (PORTABLE-WIN-ZIP)
- `desktop.yml` makes `mzlab-portable.zip` (`mzLab/mzlab.exe` + empty `portable`) on the x64 Windows job and keeps it in the `mzlab-desktop-Windows` artifact. It is not a release asset yet: that needs a name in `tools/note_release.py` and a line in `release.yml`.
- A fixed WebView2 runtime is not bundled (no pinned source to check here). If a `webview2/` folder sits beside the program in portable mode, `main` sets `WEBVIEW2_BROWSER_EXECUTABLE_FOLDER` to it (the only `unsafe` call, single-threaded start). Not tried on a real PC without WebView2.
