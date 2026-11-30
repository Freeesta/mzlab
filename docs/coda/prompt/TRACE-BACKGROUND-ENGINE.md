Read docs/coda/BRIEF.md.

# TRACE-BACKGROUND-ENGINE: the chromatogram background correction in Rust

**Goal.** The background correction of a chromatogram trace (automatic SNIP baseline, level of a chosen stretch, solvent front) is computed by the Rust engine and reachable from the CLI; the page only sends the parameters and draws the result.

**Why.** Audit C, rule "all logic in Rust" and parity, on origin/main `fef1f149`. Every area and height read on a corrected trace depends on arithmetic that exists only in JavaScript:
- `mzlab/web/fondo.js:13-18` `snipBaseline` (SNIP with the LLS transform), `:20-24` `lift`, `:33-38` `auto`, `:41-48` `front`, `:50-63` `stat` / `tract`, `:66-71` `apply`; applied at `mzlab/web/grafici.js:46-48`.
- The corrected series is the one integrated on the chart and the one sent to the integration table (`mzlab/web/integrazioni-tracce.js:22-31`, window field `corr`).
- Rust has `snip_baseline` only inside the peak picker (`crates/mzlab-picchi/src/signal.rs:275`); there is no route equal to `FONDO.apply` and no CLI flag, so `mzlab-cli peak table` cannot reproduce a table made on a corrected trace.
- Test today: `tests/test_fondo.py` runs `tests/fondo_node.js` (JavaScript against itself).
- The flat-window background is already in Rust (`chrom_background::flat_window`, `QUALITA.flatWindow`): the model to follow.

**Read first.** `docs/agenti/data-tools.md` lines 40-50 only; `mzlab/web/fondo.js` whole (86 lines); `crates/mzlab-core/src/chrom_background.rs` head; `docs/agenti/cli-agenti.md`.

**Done means.**
- Rust functions in `mzlab-core` for the three modes with the parameters of `p.fondo` (`mode`, `w`, `ib`, `zd`); the output carries the corrected values and the levels the chip shows. Nothing is clipped, as today.
- Site: wasm export through the existing `peaks-worker.js` / `QUALITA` path (async, like `flatWindow`); `fondo.js` keeps the panel state and `migra` only.
- CLI: a flag or route on the trace commands (`trace xic`, `peak table`) that applies the same correction, logged in the output; `--json` keys stable; catalogs and schema regenerated; compact `commands --json` under 33,000 B.
- Golden values: the cases of `tests/fondo_node.js` become a Rust test with the old JavaScript numbers as golden (model: `crates/mzlab-core/tests/peakq_lr_parity.rs`); any difference is stated with numbers in the PR body. Parity test site = app = CLI on a synthetic trace. Neither test exists on `fef1f149`.
- No slower drawing: the trace of `tests_e2e/misura_macchine.py` (drag draw p50) is within noise of main; numbers in the PR body.
- `docs/agenti/data-tools.md` updated; `python3 tools/pre_pr.py` green; wasm caps not raised.

**Out of scope.** The spectrum background (`fondo-spettro.js`), the difference with a blank (already in the engine), the `edges` area (row `EDGES-AREA-ENGINE`).

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
