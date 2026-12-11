Read docs/coda/BRIEF.md.

# BP4NTA-PAGE: the BP4NTA sheet and the PFAS levels in the site and the app

**Goal.** `flow bp4nta` (`bp4nta/1`, `mzlab_core::bp4nta`, `docs/agenti/mzrun.md` "BP4NTA reporting sheet") exists in the CLI and as `bp4nta_sheet` of the `.wasm` `flowstat`, but no page calls it, because the site writes no `mzrun/2` record. Give the user a way to get the sheet without the terminal: an "Export BP4NTA sheet" action where a run is reported (the study report `rapporto.js` or the Flow run panel; pick the one where the run record or the plan, prov and roles are at hand and say why) that takes a `.mzrun.json` the user loads (file picker, OPFS) and, when the PFAS panel has a `pfas/1` text, passes it too; the user may type the missing fields (the `--fields` object) in a small form listing `missing` with each field's `asks`; download JSON and CSV. In the app the same through the native route (same bytes).

**Read first.** `docs/agenti/mzrun.md`, `docs/agenti/high-resolution-statistics.md` (PFAS page `pfas.js`, `rust-pfas.js`), `docs/agenti/wasm-caps.md` (`flowstat` is loaded lazily), `mzlab/web/rapporto.js`.

**Done means.** the action in the site (`.wasm` `flowstat`, lazy) and in the app (native) with an e2e test on the synthetic record `tests/data/mzrun/record.mzrun.json` whose download equals `mzlab-cli flow bp4nta` byte for byte; texts through `lang/` keys; `python3 tools/pre_pr.py` green.

**Out of scope.** Writing `mzrun/2` records in the site (its own row when the owner asks); new PFAS levels beyond 4 and 5b.

**Follow-ups.** Closing step of the brief.
