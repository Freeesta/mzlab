Read docs/coda/BRIEF.md.

# APP-KEYS-WIN-LINUX: the standard keys on Windows and Linux

**Goal.** On Windows and Linux, where the app has no menu bar, the keys of the macOS menu work with Ctrl: Ctrl+O open files, Ctrl+Shift+O open folder, Ctrl+E export report, Ctrl+comma settings, Ctrl+1 / Ctrl+2 Data / Drawing, Ctrl+B side panel, F11 full screen, Ctrl+W and Alt+F4 close (through the close questions), Ctrl+Q quit on Linux. They are listed in the shortcuts help.

**Why.** Desktop study (`docs/studies/DESKTOP_UX_STUDY.md`). PR 4357 gives macOS a native menu with these keys and says Windows and Linux get none because the header is the title bar. HIG Settings and the Windows guidance both expect the standard keys; a user who moves between the lab PC and a Mac should not relearn them.

**Read first.** PR 4357 (`crates/mzlab-desktop/src/menu_table.rs`, `shim/desktop-menu.js`; if it is not merged yet this task waits: say so and stop), `mzlab/web/azioni.js` and `azioni-tasti.js` (one keydown runs the `shortcut` of each action; existing keys win), `commands.js`, `docs/agenti/data-bar.md`, PR 4393 `quit_guard.rs`.

**Scope.**
- One table drives both systems: the Windows / Linux keys are derived from `menu_table.rs` (Cmd becomes Ctrl; platform exceptions F11, Alt+F4, Ctrl+Q written in the table), so a new menu item gets its key everywhere. A test fails when an item has a key on macOS and none here without a stated reason.
- The shim binds them on Windows and Linux only and calls the same page entry points as the menu; never inside a text field for keys that type; no clash with the page's keys (Ctrl+K, Alt+1/2, Shift+H): the test of PR 4357 covers both tables.
- F11 toggles full screen and the header gives back the room of the window buttons; Esc leaves full screen only if nothing else uses Esc.
- The shortcuts help shows the app keys with the right modifier per system.

**Done means.** Table tests; `e2e_shim.py` step per key with the fake Tauri on a Windows user agent. `python3 tools/pre_pr.py` green. App-only window behaviour: no `.wasm` or CLI leg (state it in the PR body).

**Out of scope.** A menu bar on Windows or Linux; new actions; the site.

**Follow-ups.** Closing step of the brief.
