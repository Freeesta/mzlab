Read docs/coda/BRIEF.md.

# APP-SETTINGS-PROBE: find every panel option that is not remembered

**Goal.** Follow-up of APP-SETTINGS-KEPT. The key pin cannot see a control whose value lives only in a variable. Write an e2e that opens a synthetic low-resolution and a high-resolution file, changes every checkbox, switch, select and number field of the panel bars, menus and the Settings dialog, reloads, and lists the ones that went back to default. Fix each one with the existing storage helper (`NOMI.KEY`), or list it as work/state in `tests/settings_kept.json` with the reason.

**Read first.** `tests/settings_kept.json`, `tests/test_settings_kept.py`, `tests_e2e/e2e_settings_kept.py`, `mzlab/web/settings.js`, `docs/agenti/export-data.md`.

**Done means.** the probe lists zero unexplained resets; the app webview keeps the same choices after a relaunch (check on the Mac if needed: `needs owner decision` is not required, only the Mac being on). `python3 tools/pre_pr.py` green.

**Out of scope.** Unsaved work (APP-QUIT-RESULTS).

**Follow-ups.** Closing step of the brief.
