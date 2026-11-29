Read docs/coda/BRIEF.md.

# KINETIC-CLASS-CARD: Class counts on the card of the kinetic class step

**Goal.** The Flow card of `table.kinetic_class@1` and its entry in the list of feature tables show the class counts (bell, rising, decreasing, background) and the defaults used (factor, drop, pseudocount with its origin), read from `counts`, `params` and `choices` of `kinetic-class/1`. Rows are never removed; the bar only counts.

**Why.** mzflow study: the owner builds a TP feature table step by step and sees each step. `docs/studies/MZFLOW_SCREENS.md` §B (row "B kinetic class"), the finished card example.

**Read first.** `docs/agenti/high-resolution-statistics.md` (`table.kinetic_class@1`), `docs/schemi/kinetic-class-1.json`, `flow/lazy/flow-live-card.js`, `flow/lazy/flow-run-end.js`, `flow/lazy/flow-web-stat.js`.

**Already on main (checked 28 Nov, re-check before coding).** The step, its `.wasm` function `flow_kinetic_class` and the native executor; the card shows nothing specific to it.

**Done means.** 1. The counts come from the JSON the step wrote (no number computed in JS); a step that failed shows its `err.*` text. 2. Texts through `lang/` keys. 3. An e2e check on a synthetic table (pattern: `tests_e2e/e2e_flow_web_stat.py`).

**Out of scope.** Drawing the curves (FEATURE-KINETICS), the class as a table column (KINETIC-CLASS-TABLE).

**Follow-ups.** Closing step of the brief: delete your row and this file; delete your id from the `needs first` cells; name each concrete follow-up in the PR body and add its row and prompt.
