# Portable mode (USB stick)

Part of #5553 (`PORTABLE-DATA-DIR`). Code: `crates/mzlab-desktop/src/portable.rs`.

- On: a file named `portable` beside the program (the `.exe`, the AppImage, or the folder of the `.app`), or `MZLAB_PORTABLE=1`. `MZLAB_PORTABLE=0` forces it off.
- Then settings, `window.json`, `look.json`, `recent.json`, the session, the self-update files and the engine cache live in `data/` beside the program; the web view files go to `data/webview`.
- Self-update is off in portable mode: it would replace the program on the stick. Update by replacing the files.
- A stick that cannot be written falls back to the system folders, so nothing breaks on a locked stick.
- Open parts of #5553: Windows zip with WebView2 inside, Linux/macOS recipes, old-PC path, user page, CI check on a clean runner. Not measurable from the cloud: the "nothing written outside the stick" check needs a real stick.
