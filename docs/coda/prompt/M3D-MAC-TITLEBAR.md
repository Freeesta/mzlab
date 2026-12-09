Read docs/coda/BRIEF.md.

# M3D-MAC-TITLEBAR: room for the macOS traffic lights in full-window dialogs

**Goal.** In the macOS app (`TitleBarStyle::Overlay`) `crates/mzlab-desktop/shim/desktop-titlebar.css` gives 78 px only to the page `header`. The 3D viewer (`dialog.m3d`, full window) draws its read-out line at the top left, under the traffic lights.

**Do.** Give the same left room (and not in full screen, `desk-fs`) to the top line of `dialog.m3d` and of any other dialog that covers the whole window (find them; list them in the PR). CSS only in the shim file.

**Read first.** `desktop-titlebar.css`, `docs/agenti/header.md`, `mappa3d.js` (`.m3d-read`).

**Done means.** A test (existing desktop titlebar test or a new e2e that adds `html.desk-mac`) asserts the read-out starts right of 78 px. App-only by nature (the site has no traffic lights): state this as the technical limit.

**Out of scope.** Anything not named in the goal; defaults not named here.

**Follow-ups.** Closing step of the brief.
