Read docs/coda/BRIEF.md.

# APP-SETTINGS-KEPT: every setting is remembered by itself

**Goal.** No setting is lost at close or restart, in the site and in the app, and no question is ever asked for them. A test pins the list.

**Why.** Owner (9 Dec 2026): settings are always remembered; only work (drawings, tables) asks.

**Read first.** `grep -n localStorage mzlab/web/*.js`, `crates/mzlab-desktop/src/store.rs`, `docs/agenti/export-data.md` (storage inventory), `docs/agenti/reset.md`.

**Scope.**
- Inventory every setting (panel options, thresholds, view choices, language-free toggles, Drawing shortcuts) and where it is stored; list any that resets on restart.
- Store each missing one with the same helper as the others; in the app check that the webview storage survives an update and a relaunch.
- Add a pinned list test (setting key, default) so a new setting without storage fails.

**Done means.** The inventory in the docs, the pin test, an e2e that changes three settings and reloads. `python3 tools/pre_pr.py` green.

**Out of scope.** Unsaved work (APP-QUIT-RESULTS).

**Follow-ups.** Closing step of the brief.
