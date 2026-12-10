# Desktop app: recent files and folders

Current state of the list of what the app opened last (`crates/mzlab-desktop`). App only: no `.wasm` or CLI leg (the site keeps its files in OPFS).

- **Code**: `crates/mzlab-desktop/src/recent.rs`, pure rules and the file; no window system. Tests: `recent_tests.rs`.
- **File**: `recent.json` in the data folder: entries `{paths, kind (file|folder), opened}`, newest first, at most 12 (`CAP`).
  A missing or damaged file is an empty list, never an error.
- **Rules**: the paths of an entry are sorted, so one dialog or drop of the same files is one entry whatever the order; adding the same
  set again moves it to the top; the 13th drops the oldest.
- **For the page** (`Recent::view`): name, number of files, parent folder name, date, `missing` (any path gone); never the full path.
- **Noted** (`recent_cmd.rs::note`): the files of the system dialog, a drop, the folder dialog and an entry opened again; only paths that exist.
  Files of the remembered data folder are not noted (they have their own list).
- **Commands**: `recent_list` (names only), `recent_open {i}` (registers the paths like the dialog and returns the stubs; a path that is gone
  is an error), `recent_remove {i}`, `recent_clear`.
- **Page**: `mzlab/web/recent-list.js` (loaded by `desktop-shim.js`) draws «Recent» under the drop area of the start page, nothing when empty; a
  missing entry is greyed with «not found» and a × to remove it; «Clear recent» empties it; redrawn when the window gets focus. Texts: `lang/en/recent.js`.
- **Tests**: `crates/mzlab-desktop/tests/e2e_shim_recent.py` (fake Tauri: drawn, opens, removes, clears; in `desktop.yml`).
- **Not done yet**: the macOS Dock menu and File > Open Recent, the Windows jump list (next step of the queue row APP-RECENT-FILES).
