Read docs/coda/BRIEF.md.

# MS2-LINK-UI: Show the MS2 links and link or unlink by hand in the Flow page

**Goal.** The `ms2links/1` result of `features.ms2_link` shown as a real `<table>` in the Flow results (row, file, precursor, CE, apex RT, scans, Δm/z, ΔRT, N-rule parity, auto/user, decisions with their outcome and the auto log), with a button per link to unlink it and a form to link a file's MS2 to a row; each click calls `ms2_decide` of the `hr` .wasm (the same text as `mzlab-cli spectrum link`), keeps the decisions file as a plan input (`S.samplesJson`) and reruns the step.

**Why.** mzflow study row 9 (`docs/studies/MZFLOW_STUDY.md`, `MZFLOW_SCREENS.md` §D): the user decides and sees every decision. MS2-LINK-FILES delivered the engine, executor, CLI and wasm, not the buttons.

**Read first.** `flow/lazy/flow-web-ms2links.js`, `crates/mzlab-feat/src/ms2links/`, `docs/schemi/ms2links-1.json`, `flow/lazy/flow-web-qc.js` (a plan file picked in the results), `docs/agenti/flow-web.md`.

**Already on main.** Executor on site and app with a byte test (`tests/test_ms2links_wasm.py`), `ms2_decide` export, `spectrum link` command. No view, no buttons.

**Done means.** 1. The view and the two actions, text through `lang/` keys. 2. An e2e test (`tests_e2e/`) that unlinks one link and links another on the synthetic fixtures of `crates/mzlab-feat/tests/data/ms2links`, and gets the bytes of `flow run` with the same decisions. 3. Desktop app: the same view.

**Out of scope.** Changing the engine or the schema.

**Follow-ups.** Closing step of the brief: delete your row and this file; delete your id from the `needs first` cells; name each concrete follow-up in the PR body and add its row and prompt.
