Read docs/coda/BRIEF.md.

# TP-LINK-RULES-PORT: tp.link reads registries made with a user rule file

**Goal.** `tp.link` and `tp.filter` accept the `hypotheses/3` of a `tp.generate` that used the optional `rules` port (a user `regole_tp/3` file), instead of refusing it with `err.flow.link.hypotheses`.

**Why.** `link_evidence` (`crates/mzlab-ops/src/run/feat/run_tp.rs`) rebuilds the registry with the bundled rules and compares bytes, so a registry made with another rule file stops the chain. The rule file is not in the registry, so `tp.link` needs it as an input.

**Read first.** `docs/agenti/mzfeat-tp.md` ("Generations of `tp.generate`"), `docs/agenti/cli-passi.md` (`tp.generate`, `tp.link`), `crates/mzlab-cli/src/flow_link.rs`, `crates/mzlab-cli/src/flow_generate.rs` (the `rules` port).

**Already on main (re-check before coding).** `recorded_params` in `run_tp.rs` reads steps, cap, log and the typed filter from the registry; `link_evidence` takes `rules` as bytes.

**Done means.** 1. An optional `rules` port on `tp.link` (and the page's plan file) passed to `link_evidence`; a registry made with another file is still refused. 2. wasm + native + CLI byte test. 3. Agent docs. Catalog headroom is tiny: check `python3 tools/controlla.py` first.

**Out of scope.** New rules; BioTransformer.

**Follow-ups.** Closing step of the brief.
