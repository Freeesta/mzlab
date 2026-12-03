Read docs/coda/BRIEF.md.

# PFAS-APP-OP: the PFAS panel in the desktop app through a native op

**Goal.** The Statistics (high resolution) PFAS panel gives the `pfas/1` bytes of `mzlab-cli table pfas` in the desktop app too, not only on the site.

**Why.** PFAS-ENGINE moved the arithmetic to `mzlab_feat::pfas` / `flow_pfas`; the site reaches it through the worker op `pfas` (`mzlab/web/rust-pfas.js`, `rust-worker.js`). The app bridge (`rust-bridge.js`, `rust-nativo-pagina.js`) has no `pfas` op, so `mzlab/web/pfas.js` `compute` cannot run there; the CLI route covers agents only.

**Read first.** `grep -n 'PFAS' docs/agenti/INDICE.md` and that area file; `mzlab/web/pfas.js` (`compute`); `mzlab/web/rust-pfas.js`; how another native op is served (`natplan`, `natsamples` in `crates/mzlab-desktop/`).

**Done means.**
- A native op `pfas` in the desktop app calls `mzlab_feat::flow_pfas::pfas_text` (or the per-file functions) on the files the page names and returns the same bytes as `mzlab-cli table pfas --json`.
- A parity test app = CLI on a synthetic table and MS2 (the site leg is `tests/test_pfas_wasm.py`).
- `python3 tools/pre_pr.py` green; `crates/mzlab-desktop/` is in the risks of the PR.

**Out of scope.** New PFAS lists or thresholds; the Kendrick panel.

**Follow-ups.** Closing step of the brief.
