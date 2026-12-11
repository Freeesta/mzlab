Read docs/coda/BRIEF.md.

# HR-WASM-UNDER-CAP: hr .wasm back under 1,945,600 B (not before 14 Dec)

**Goal.** Bring the `hr` .wasm module back under 1,945,600 B and lower `tetto` in `tools/moduli/hr.toml` again, logging it in `docs/agenti/wasm-caps-log.md`. Start from what #4318 (presence at time 0 against the row-window noise) pulled in: +46,932 B for one rule suggests a dependency that drags in formatting, sorting or a second copy of an engine; find it with `twiggy` or by building before and after that commit.

**Read first.** `tools/moduli/hr.toml`, `tools/cargo_wasm.sh`, `tools/wasm_opt.sh`, `python3 tools/moduli.py --row hr`.

**Done means.** CI line `hr .wasm (optimised)` under 1,945,600 B and the cap back to that value or lower; results byte-identical in site, app and CLI, no golden regenerated.

**Out of scope.** New features.

**Follow-ups.** Closing step of the brief.
