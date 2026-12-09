Read docs/coda/BRIEF.md.

# APP-QUIT-RESULTS: ask to save results that were not exported

**Goal.** Closing the app (window, Cmd+Q, menu) with results that exist only on screen asks Save / Do not save / Cancel, like a Mac app: an edited or freshly built feature table, edited TP rows or proposals, notes. Nothing new since the last export = no question.

**Why.** Owner (9 Dec 2026). The Draw canvas is covered (`docs/agenti/drawing-unsaved.md`); a first quick survey found no other area with a dirty state, so a table edited and not exported is lost.

**Read first.** `docs/agenti/drawing-unsaved.md`, `crates/mzlab-desktop/src/quit_guard.rs`, `memoria-avviso.js` `choiceBox`. First list, with `grep -n localStorage` and the notebook code, what each area already keeps by itself (so it needs no question) and what it does not; put the list in `docs/agenti/` and in the PR body.

**Scope.**
- One shared «dirty» registry on the page (area, label, save function); the quit question lists the areas and Save runs their own exports. Draw becomes its first entry.
- Areas that autosave in the notebook are not asked.
- Texts through `lang/` keys; site gets the `beforeunload` prompt from the same registry.

**Done means.** Node test with a fake Tauri; e2e for one table area; the survey list in the docs. `python3 tools/pre_pr.py` green.

**Out of scope.** Settings (APP-SETTINGS-KEPT); running jobs (APP-QUIT-JOBS).

**Follow-ups.** One row per area found without a dirty state.
