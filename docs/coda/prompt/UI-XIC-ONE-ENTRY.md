Read docs/coda/BRIEF.md.

# UI-XIC-ONE-ENTRY: One entry point for "Extract ion (XIC)"

**Goal.** The owner sees "+ XIC" in the work-area bar (`#np-xic`) and "XIC" in the Extract group of the panel bar as duplicates: both open the same dialog. He chose one of two designs of `docs/studies/UI_MENUS_STUDY.md`, section 5 (the row's `needs first` cell held the question; the coordinator tells you the answer). Build that one.
- **X1 (recommended): the panel bar owns XIC.** `#np-xic` is removed. One registry action is the entry: Extract "XIC" for every chart backed by scan data (chromatogram, XIC, map: the dialog; spectrum: the existing clicked-ion button and its m/z chip; UV trace: "XWC" as today), the hint state of the panel bar when no chart is selected (one button "Extract ion (XIC)..."), key X anywhere in the Data view, and Search.
- **X2: the top row owns XIC.** `#np-xic` stays and the Extract "XIC" button leaves the chromatogram bar (right-click, key X and Search stay).

**Read first.** The study, section 5; `docs/agenti/actions.md`; `mzlab/web/azioni-barra.js` (row `xic`), `pbar.js` (hint state), `eventi.js` (`chrom.xic`, the `#np-xic` wiring), `pannelli.js` (`openXic`), `barra.js` (command `xic`), `empty-hint.js`, `tour.js`, `explore.js` (`toolbar()`), `area-lavoro.js`, `avvio-progressivo.js`.

**Done means.** For X1:
- With no chart, with only a spectrum, with only a map and with a chromatogram open, exactly one visible control opens the XIC dialog and it works; an e2e covers the four cases.
- Search command `xic` runs the action and asks the engine whether scan data exist: no click on a DOM id.
- The hint of an empty XIC panel (`empty.xic`) points at the panel-bar button and its click opens the dialog for that panel.
- The tour step targets the panel-bar button; `tour.xicpanel.text` names "XIC in the Extract group".
- `#np-xic` and its references are gone from the web files; the "has scan data" test of `explore.js` lives in the action's `available`.
- One name: "Extract ion (XIC)..." in tooltip, right-click, Search and dialog title (`panel.xic.title`, `bar.addXic.title` removed).
- The 14 e2e files that used `#np-xic` call one helper in `tests_e2e/lib.py`; no test skipped. `controlla_i18n.py`, `verifica.py --changed`, `pre_pr.py` green; `docs/agenti/actions.md` and `data-bar.md` updated.


For X2: the `xic` row leaves the chromatogram panel bar, the e2e that pressed it use `#np-xic` or key X, the three tooltips become one name, docs updated, same checks green.

**Out of scope.** The XIC dialog itself, the spectrum ion chip, the map sight, XWC logic, the "+ Add" menu for narrow windows. Interface only: no engine or CLI route changes; say so in the PR body.

**Follow-ups.** Closing step of the brief: delete your row and this file.
