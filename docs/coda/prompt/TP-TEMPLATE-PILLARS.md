Read docs/coda/BRIEF.md.

# TP-TEMPLATE-PILLARS: the TP study template with the class and pillar steps

**Goal.** In `docs/recipes/tp-study.mzflow.json` and the "TP study" Flow template (`flow/lazy/flow-names.js`, id `tpstudy`): replace `table.compare` (`cls`) by `table.kinetic_class` and end the plan with `tp.pillars`, instead of reading the pillars from `lnk`, `dig` and `kin` by hand.

**Why.** TP-TEMPLATE was built before KINETIC-CLASS and LINK-PILLARS existed; its recipe says so ("The three pillars are not one step yet").

**Read first.** `docs/agenti/recipes.md` ("TP study"), `crates/mzlab-cli/src/workflow_tp_tests.rs`, `tests/flow_modello_tpstudy.js`, the docs of the two steps.

**Done means.** 1. Plan, template and test updated together; `flow_modello_tpstudy.js` still proves the template is the saved plan. 2. `workflow_tp_tests.rs` asserts the class column and the pillar counts on the synthetic series. 3. The recipe section drops the "not one step yet" line.

**Out of scope.** Two parents; the C table step (TP-SUSPECT-TABLE).

**Follow-ups.** Closing step of the brief.
