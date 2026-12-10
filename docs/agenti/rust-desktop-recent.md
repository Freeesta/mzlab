# Desktop app: recent files and folders

Current state of the list of what the app opened last (`crates/mzlab-desktop`). App only: no `.wasm` or CLI leg (the site keeps its files in OPFS).

- **Code**: `crates/mzlab-desktop/src/recent.rs`, pure rules and the file; no window system. Tests: `recent_tests.rs`.
- **File**: `recent.json` in the data folder: entries `{paths, kind (file|folder), opened}`, newest first, at most 12 (`CAP`).
  A missing or damaged file is an empty list, never an error.
- **Rules**: the paths of an entry are sorted, so one dialog or drop of the same files is one entry whatever the order; adding the same
  set again moves it to the top; the 13th drops the oldest.
- **For the page** (`Recent::view`): name, number of files, parent folder name, date, `missing` (any path gone); never the full path.
- **Not wired yet**: commands `recent_list`, `recent_open`, `recent_clear`, the start page list and the system menus come in the next steps
  of the queue row APP-RECENT-FILES.
