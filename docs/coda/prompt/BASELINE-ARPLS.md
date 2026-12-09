Read docs/coda/BRIEF.md.

# BASELINE-ARPLS: arPLS baseline beside SNIP and AsLS

**Goal.** An `arpls` choice wherever the AsLS baseline can be chosen, for chromatograms and UV traces with drifting baselines.

**Why.** arPLS (Baek et al., Analyst 140:250, 2015) sets the weights from the residual distribution, so it needs no asymmetry `p`. mzmine 4.11 added it. `crates/mzlab-picchi/src/signal.rs` already has the pentadiagonal solver of AsLS.

**Read first.** `crates/mzlab-picchi/src/signal.rs` (`asls_baseline`, `snip_baseline`), `crates/mzlab-picchi/README.md`, `crates/mzlab-feat/src/trace_params.rs`.

**Scope.** Own implementation from the paper; reuse the AsLS solver; `lam` and `ratio` parameters with printed defaults; same downsampling rule as AsLS. Opt-in: no default changes. Wasm size within the per-PR rule.

**Done means.** Synthetic tests (Gaussian peaks on a curved baseline: residual under a stated bound; flat signal unchanged); parity site, app, CLI. `python3 tools/pre_pr.py` green.

**Out of scope.** Changing which baseline is the default.

**Follow-ups.** Closing step of the brief.
