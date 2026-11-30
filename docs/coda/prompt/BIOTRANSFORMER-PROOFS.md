Read docs/coda/BRIEF.md.

# BIOTRANSFORMER-PROOFS: the proofs search the imported hypotheses

**Goal.** `tp.link` and `tp.filter` take a registry from `tp.generate` that holds imported entries (BioTransformer output), search them like the rule hypotheses, and keep their `provenance` in every later table and report.

**Why.** `tp.generate` takes an `imported` input and keeps each compound with its provenance (PR of BIOTRANSFORMER-IO). The proofs rebuild the hypotheses from the rules and the parent only (`same()` in `crates/mzlab-ops/src/run/feat/run_tp.rs` passes no imported lists), so a registry with imported entries fails them with `err.flow.link.hypotheses`.

**Read first.** `docs/agenti/biotransformer.md`, `docs/agenti/mzfeat-tp.md`, `docs/agenti/flow-web.md` (tp.link@2 in the browser, `.tp.mzfeat` state).

**Already on main (re-check before coding).** Export, reader, `imported/1`, provenance in `hypotheses/3` and the `imported` log block.

**Done means.** 1. `tp.link` and `tp.filter` accept the registry of a `tp.generate` with an `imported` input: either they take the lists as inputs too or they read the imported entries from the registry (choose the smaller change; the choice is logged). 2. The provenance reaches the `tp.link` rows. 3. Site (`.wasm`), app and CLI give the same bytes, tested on `tests/dati/biotransformer_output.csv`; the `MZHYPO` state of `state.rs` keeps what the proofs need. 4. Agent docs.

**Out of scope.** Running BioTransformer; the page UI (BIOTRANSFORMER-SITE).

**Follow-ups.** Closing step of the brief.
