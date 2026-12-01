Read docs/coda/BRIEF.md.

# UI-HIDE-IDLE: Hide bar and header controls that can do nothing

**Goal.** With one file loaded the Data view shows eight disabled controls (study `docs/studies/UI_MENUS_STUDY.md`, findings F6 and F10). Rule of the study: a control that can do nothing for a structural reason is not shown; disabled-with-reason stays only for a state the user changes in a moment (redo, zoom back). Apply it, and show "enlarge" once per chart.

**Read first.** The study (sections 2, 3, 4 A.4-5); `docs/agenti/data-bar.md`, `docs/agenti/actions.md`; `mzlab/web/pannelli.js` (`ctl()`), `explore.js` (`toolbar()`), `area-lavoro.js` (`NAV_OFF`), `azioni-barra.js` (row `max`), `pbar.js`. First check that PRs #3876 (layout selector) and #3881 (file picker) are merged: if one is still open, stop and tell the coordinator, because they edit the same lines.

**Done means.**
- Hidden, not disabled, when they cannot act: the file picker and its two arrows (`#fprev`, `#fsel`, `#fnext`) with fewer than two files of the experiment type; the file selector of a spectrum or map header with one ticked file; the "Overlay files" box (today a disabled 1 x 1 px input); the "Subtract file" row of the correction menu with one file. They come back as soon as a second file is loaded or ticked, without a reload, and the keyboard order stays logical.
- "Enlarge" is in the panel header only (next to close); the `max` button leaves the panel bar; key F and the right-click entry stay. With one button left, the "Output" group shows no label.
- The work-area bar does not jump in height when the picker appears or goes.
- e2e: one test loads one file, then a second, and checks each control above in both states; tests that asserted `disabled` on these controls assert `hidden`; no test skipped. `verifica.py --changed` and `pre_pr.py` green; docs updated.
- PR body: before/after screenshots at 1440 px with one and with three files (or the waiver the brief allows) and the count of visible and disabled controls before and after.

**Out of scope.** Renames (`UI-NAMES`), the XIC entry (`UI-XIC-ONE-ENTRY`), redo and "Reset zoom" (they stay disabled-with-reason), any change to what the selectors do. Interface only: no engine or CLI route changes; say so in the PR body.

**Follow-ups.** Closing step of the brief: delete your row and this file.
