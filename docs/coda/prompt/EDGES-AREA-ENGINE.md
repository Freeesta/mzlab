Read docs/coda/BRIEF.md.

# EDGES-AREA-ENGINE: one `edges` area for the chart label and the table

**Goal.** An integration window with the `edges` baseline shows the same area and height on the chart label and in the integration table, on every trace, negative values included.

**Why.** Audit C, S1 (two numbers for one window), on origin/main `fef1f149`. The chart label comes from JavaScript, the table from Rust, and the two differ in one branch:
- `mzlab/web/picchi.js:19` `edge3` ends with `Math.max(0, t / c)` ("never below the zero line"); `picchi.js:6-17` `integ()` uses it; `mzlab/web/grafici.js:432` writes its result on the record.
- `crates/mzlab-core/src/manint_edges.rs:7-10` `edge3` has no clamp; `:14-28` `edges_area` feeds `manint.rs:353`.
- The table measures the series the page draws (`mzlab/web/integrazioni-tracce.js:22-31`): a DAD trace below zero or a background-corrected trace (`fondo.js`, noise centred on 0) has negative edge means.
- Numbers (Gaussian of height 1000 on an offset of -50, window 1.1-1.5 min, 0.01 min steps): page area 3311.93, height 950; engine formula 4511.93, height 1000.00 (ratio 0.734).
- The tests compare the two on positive traces only: `tests_e2e/e2e_integra_modi.py:95-99`, `e2e_integra_estesa.py:49-50`, `e2e_integra_barre.py:27`.

**Read first.** `docs/agenti/data-integration.md` (baseline modes, line 32), then the lines above. `grep -n 'edges' docs/agenti/INDICE.md`.

**Done means.**
- One definition, in Rust. The page asks the engine for the `edges` area, height and apex (a wasm export next to the existing ones of `peaks-worker.js` / `QUALITA`, the same function `manual_table` uses); `integ()` and `edge3` keep no arithmetic of their own, and the dashed line drawn is the engine's line.
- The clamp is one choice, stated in the PR body with both numbers on the synthetic trace above; the default keeps the bytes of `peak table` unchanged for traces that never go below zero. If the two behaviours are both wanted, it is a logged option of the CLI and of the page, not a silent difference.
- The CLI route (`mzlab-cli peak table`, `peak area` if it has `edges`) gives the same number as the page: parity test site = app = CLI on a synthetic trace with a negative edge mean and on a positive one. The test fails on `fef1f149` (3311.93 against 4511.93) and passes after.
- Saved notebooks with `edges` records open with the same numbers as before on non-negative traces (test).
- `docs/agenti/data-integration.md` updated; `python3 tools/pre_pr.py` green; guards not raised (engine `.wasm` cap, startup list `L`, compact `commands --json` under 33,000 B).

**Out of scope.** The `zero` and `line` baselines, the automatic integration, the background correction itself (`TRACE-BACKGROUND-ENGINE`, in row `AUDIT-C-LOW`).

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
