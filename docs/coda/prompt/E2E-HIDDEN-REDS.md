Read docs/coda/BRIEF.md.

# E2E-HIDDEN-REDS: five e2e scripts that were green without running

**Goal.** `e2e_flow_live`, `e2e_flow_web_quant`, `e2e_pipeline`, `e2e_pipeline_nominal` and `e2e_flow_web_uv` pass in `sito-e2e` with wasm-bindgen installed; each cause is fixed, not the check loosened.

**Why.** Once `tools/verifica.py` counted SKIP as red in CI (PR `E2E-SKIP-COUNTS-GREEN`) and `sito-e2e` installed wasm-bindgen, these four ran for the first time on the CI runner and failed (run 46683951327, head `5cf0746`):
- `e2e_flow_live`: step «a plan without the node: Issues offers both remedies ...» `Page.evaluate: Error: err.flow.key.unknown` from `flow-check.js` (`members` / `checkShape`).
- `e2e_flow_web_quant`: step «quant.curve gives the calibration JSON and the concentrations CSV ... cu.concentrations» FAIL with an empty message.
- `e2e_pipeline`: step «table: engine view with chips and «N of M rows» ...» `Page.select_option: Timeout 30000ms exceeded`.
- `e2e_pipeline_nominal`: TIMEOUT after 600 s.
- `e2e_flow_web_uv` (next run, green once before: maybe unstable): step «... byte for byte (narrow)» FAIL, progress stays `'stato': 'waiting'`.

**Read first.** `docs/agenti/test.md`; the four scripts; `.github/workflows/sito-rust.yml` job `sito-e2e`. Reproduce locally with `python3 tools/build_site.py`, `tools/build_feat_wasm.sh site/static`, then `python3 tools/verifica.py --only <name>`; delete `site/` afterwards.

**Done means.** Each script green in `sito-e2e` on the PR; for each, say in the PR body whether the cause was the script, the engine or the runner. A real engine or parity bug is fixed in Rust, not hidden. No test is skipped, loosened or listed in `tools/noti_rossi.txt` to get green.

**Out of scope.** The SKIP rule itself; other scripts.

**Follow-ups.** Closing step of the brief.
