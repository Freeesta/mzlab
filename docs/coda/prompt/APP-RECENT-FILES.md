Read docs/coda/BRIEF.md.

# APP-RECENT-FILES: recent files and folders on the start page and in the system

**Goal.** The empty start page of the app lists the last files and folders opened ("Recent"), one click reopens them; the same list is in File > Open Recent (macOS menu), in the Dock menu and in the Windows jump list. "Clear recent" empties it.

**Why.** Desktop study (`docs/studies/DESKTOP_UX_STUDY.md`). Every start of the app is empty (`QQRESET.cold()`), so the user finds yesterday's files by hand. HIG Dock menus and every document app (Skyline start page, VS Code) offer recents. The paths never leave the computer.

**Read first.** `crates/mzlab-desktop/src/pick.rs` (`register`), `open.rs` (`take_opened`, `hand_over`), `store.rs` (`files.json`), `libraries.rs` (`Config`), the landing in `mzlab/web/index.html` (`#drop`, `#droplink`), `cartella-puntata-desktop.js`, PR 4357 (`menu_table.rs`, `shim/desktop-menu.js`) if merged, `docs/agenti/data-folder.md`.

**Scope.**
- Rust, pure and tested: `recent.json` in the app data folder, at most 12 entries (path, kind file / dataset folder / pointed folder, last opened), newest first, one entry per path, written whenever files are registered from the dialog, a drop, the system or the data folder. A group opened together (one dialog, one drop) is one entry "N files from <folder>".
- Commands `recent_list` (names, parent folder name, date, `missing` when the path is gone; never the full path to the page), `recent_open {i}`, `recent_clear`. A missing entry is shown greyed with "not found" and can be removed.
- Page: a short "Recent" list under the drop area, app only, `lang/` keys, keyboard reachable; nothing when empty.
- System: macOS `NSDocumentController.noteNewRecentDocumentURL` (Dock menu and, with PR 4357, File > Open Recent with "Clear Menu"); Windows `SHAddToRecentDocs` (jump list). Linux: none. State what was not tried in a real window.
- CLI twin: `mzlab cli` gets nothing; the site already keeps its files in OPFS (limit stated in the PR).

**Done means.** Unit tests (order, cap, duplicates, missing, clear); `e2e_shim.py` step with the fake Tauri: open, restart, the list shows the entry, a click opens it. `python3 tools/pre_pr.py` green.

**Out of scope.** Reopening the whole last session at start (APP-RESUME-SESSION); recents on the site.

**Follow-ups.** Closing step of the brief.
