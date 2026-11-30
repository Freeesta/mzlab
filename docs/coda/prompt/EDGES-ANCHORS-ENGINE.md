Read docs/coda/BRIEF.md.

# EDGES-ANCHORS-ENGINE: no baseline arithmetic left in `picchi.js`

**Goal.** `integ()` and `edge3` in `mzlab/web/picchi.js` hold no arithmetic: every number the Data view shows or places comes from the engine.

**Why.** The `edges` area, height, apex and drawn line are the engine's (`manint::edges_measure`, `peak_area` mode 3, `edgesOf` and `INTBASE`). Two JavaScript leftovers remain, and each can drift from Rust:
- `integ()` still measures a record that carries `base` (the automatic HR line `[t0, y0, t1, y1]`, `picchi.js`, `integ`) inside its two points: trapezoids minus `baseAt`, clipped at 0, never signed, no `below`.
- `edge3` (`picchi.js`) is the end mean that places handles, dots and the new `bl` of a mixed SIM/MRM anchor (`integra-estremi.js` `baseY`, `integra-segue.js` `sgDots`, `integra-valli.js` `baseAtT`, `picchi.js` `snapBase` and `edgeLine`). `tests/test_edges_area_parity.py` pins it to the engine today; it is synchronous because the worker is not.

**Read first.** `docs/agenti/data-integration.md` (baseline lines), `crates/mzlab-core/src/manint_edges.rs`, `mzlab/web/integra-base.js` (`ibArea` caches the engine's answer per record).

**Done means.**
- A record with `base` is measured by the engine (the `line` mode on its `base` or a mode of its own), the numbers of saved sessions unchanged where the trace never goes under the line (test on a saved record), and the difference where it does stated in the PR body with both numbers.
- The end means come from the engine: one request per trace (all indices, or the two ends of a window through `peak_area` with `a == b`), cached with the trace, the handle placed when it answers, never a value of its own; `edge3` and `integ()` are deleted or reduced to a lookup.
- Parity: the JavaScript leg of `tests/test_edges_area_parity.py` becomes a test that nothing of the arithmetic is left (grep) and the engine legs stay; the wasm leg fails, never skips, in CI.
- `python3 tools/verifica.py --changed` green on the integration e2e (`e2e_integra_modi`, `e2e_integra_estesa`, `e2e_integra_barre`, `e2e_integra_zero`); guards not raised; no `.wasm` cap raised beyond the CI line.

**Out of scope.** The `zero` and `line` baselines, the automatic integration, the background correction (`TRACE-BACKGROUND-ENGINE`).

**Follow-ups.** Closing step of the brief: delete your row and this file.
