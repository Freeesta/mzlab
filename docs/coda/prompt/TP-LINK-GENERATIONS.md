Read docs/coda/BRIEF.md.

# TP-LINK-GENERATIONS: tp.link reads registries of up to three generations

**Goal.** `tp.link` and `tp.filter` accept the `hypotheses/3` of a `tp.generate` made with `max_steps` 3, `max_per_generation` or a user rule file, instead of refusing it with `err.flow.link.hypotheses`.

**Why.** `tp.generate` now builds up to 3 generations from an editable rule list (SUSPECT-GEN3), but `link_evidence` (`crates/mzlab-ops/src/run/feat/run_tp.rs`) rebuilds the registry under the default parameters and compares bytes, so any non-default registry stops the chain.

**Read first.** `docs/agenti/mzfeat-tp.md` ("Generations of `tp.generate`"), `docs/agenti/cli-passi.md` (`tp.generate`, `tp.link`), `crates/mzlab-cli/src/flow_link.rs`, `flow/lazy/flow-web-tp.js`.

**Already on main (re-check before coding).** `generation_log`, `max_per_generation`, the `rules` port and the `generations` block of the registry.

**Done means.** 1. The check reads the registry's own parameters (rules version, polarity, steps, cap, rule file hash) instead of the defaults, and still refuses a registry that no run of `tp.generate` could have made; default bytes unchanged. 2. wasm + native + CLI byte test. 3. Agent docs.

**Out of scope.** New rules; BioTransformer.

**Follow-ups.** Closing step of the brief: delete your row and this file; delete your id from the `needs first` cells; name each concrete follow-up in the PR body and add its row and prompt.
