Read docs/coda/BRIEF.md.

# UI-MORE-REMOVE: Remove the "More" menu of the app bar

**Goal.** The owner wants the "More" button of the app bar gone (`#tb-more`, between the look-up tools and Search). Today it holds two web links (PubChem, BioTransformer) and, on a narrow window, the tools that do not fit. After this task there is no "More": Search (`#tb-search`, Ctrl/Cmd+K), the one button that never leaves the bar, shows on opening, before any typing, a list "Not in the bar" with the two links and the tools that `fit()` dropped at this width, above the recent commands. Nothing is lost: every entry keeps a visible, touch and keyboard route.

**Read first.** `docs/studies/UI_MENUS_STUDY.md` (sections 2, 4 A.1, 8), `docs/agenti/data-bar.md` (tool bar, search box), `mzlab/web/barra.js` (`CMD`, `DROP_ORDER`, `buildBar`, `fit`, `openMoreMenu`, the `more: true` flag), `mzlab/web/paletta.js` (empty state: recent commands).

**Done means.**
- `#tb-more`, `openMoreMenu`, the `more` flag and the `cmd.more.*` keys are gone; `np-pc` and `np-bt` no longer exist as bar buttons, the commands `pubchem` and `bio` stay in `CMD` and run from Search.
- Search opened with an empty field lists first the commands that are not visible in the bar at the current width (the two links always; the dropped tools when narrow), then the recent ones; each row is a real option of the listbox (arrow keys, Enter, tap). New text through `lang/` keys; the Search tooltip says it also lists the tools not in the bar.
- At 390, 600, 900 and 1440 px every tool of the bar is reachable either as a button or from that list (a new e2e step checks the union against `CMD`).
- The tour and help texts that name "More" are updated; `cmd.bio.kw` holds English words only.
- e2e that used `tb-more` (7 files), `np-pc` (3) or `np-bt` (2) open Search instead, through one helper in `tests_e2e/lib.py`; no test skipped. `python3 tools/controlla_i18n.py`, `python3 tools/verifica.py --changed` and `python3 tools/pre_pr.py` green; `docs/agenti/data-bar.md` describes the new behaviour.
- PR body: before/after screenshots at 1440 and 390 px (or the waiver the brief allows) and the table "entry of More -> where it is now".

**Out of scope.** The other things called "More" (phone sheet of the panel bar, phone panel header, right-click submenu: `UI-NAMES`); merging "Hide panels" and "Files"; any change to which tools are in the bar or to their order. Interface only: no engine or CLI route changes, so no parity test is due; say so in the PR body.

**Follow-ups.** Closing step of the brief: delete your row and this file.
