Read docs/coda/BRIEF.md.

# FLOW-LABEL-IN-NAME: Flow buttons keep their visible text in their accessible name

**Goal.** WCAG 2.5.3 Label in Name (docs/agenti/accessibility.md, axe `label-content-name-mismatch`, on since the axe pin of 2026-11-23): a control with an `aria-label` must contain its visible text, as whole words in order. `F.btn(icon, name, fn, text)` (`flow/lazy/flow-ui.js`) writes `name` as both `title` and `aria-label`, so every Flow button whose `text` is not inside `name` fails: «Add files» inside «Add data files from computer», «Generate metadata» inside «Take roles, times and data of files open in Data», «Run on this computer» inside «Run plan on this computer». at least 37 `F.btn` pairs after FLOW-BUTTON-LABELS (47 before); the axe step of `tests_e2e/e2e_flow_meta_grid.py` is red on them (13 nodes in the Import data card).

**Read first.** `docs/agenti/accessibility.md` («Label in Name»: prefer no `aria-label`, the name is the content, the description goes in `title`), `docs/agenti/languages.md` («Menu and button labels», `check_flow_buttons` of `tools/controlla_menu.py`), `tests_e2e/e2e_a11y_dati.py` (`NAMES`: the same rule checked by hand).

**Scope.** `F.btn` and the helpers like it (`act` of `flow-review.js`, `tb` of `flow-llm-chart-ui.js`, the local `btn` of `flow-views-qc.js`, the `el("button", …)` with both an `aria-label` and a text): a button with a visible text has no `aria-label` unless that name starts with the text; the longer description stays in `title`. Icon-only buttons keep their `aria-label`.

**Done means.** A check fails on a Flow button whose accessible name does not contain its visible text (extend `check_flow_buttons`, which already reads name and text from the scripts; never loosen it); the axe step of `e2e_flow_meta_grid` is green; every e2e that found a button by an `aria-label` that is gone finds it by role and name, by `title` or by a data mark; the changed names are in a before/after table in the PR body; `python3 tools/controlla_i18n.py` and `python3 tools/verifica.py --changed` green.

**Out of scope.** The wording itself (done in FLOW-BUTTON-LABELS), tooltips, status and error messages, the Data view (already covered by `e2e_a11y_dati`).

**Follow-ups.** Closing step of the brief: delete your row and this file.
