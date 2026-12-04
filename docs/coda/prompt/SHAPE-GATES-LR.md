Read docs/coda/BRIEF.md.

# SHAPE-GATES-LR: `peak auto-lr` and `peak table --auto`: `min_half`, `max_fwhm`, `max_asym` kept as forced with the failed check

**Goal.** Give peak auto-lr`, `peak table --auto` the optional peak-shape gates of `raw xic` and `quant targets`: `min_half`, `max_fwhm`, `max_asym` (all 0 = off, output unchanged by default).

**Why.** A weak noise peak (S/N 3 to 5) in a blank is reported as a value; `quant targets` and, since SHAPE-GATES-OTHER, `raw xic` keep it forced with the failed check.

**Read first.** `docs/agenti/value-states.md`, `crates/mzlab-core/src/shape_gates.rs` (the one implementation: `ShapeGates::set`, `checks`, `failed`, `checks_json`), `raw xic` in `crates/mzlab-core/src/rawxic_judge.rs` (`gated`) as the pattern. Code: `lr_auto_json`, `manint_auto`.

**Already on main (re-check before coding).** The shared `ShapeGates` in `mzlab-core`; `quant targets` and `raw xic` use it. Do not write a second copy.

**Done means.** 1. The gates through `ShapeGates`, defaults off, bytes unchanged. 2. A gated peak stays forced with its numbers and the failed check in the output. 3. Parity site=app=CLI, `--json` keys and the exit code of a bad value pinned, schema, catalogs, a `find_tests.rs` task. 4. Module sizes in the PR body.

**Out of scope.** The aligned CSV and `export.mztab`; changing any default behaviour.

**Follow-ups.** Closing step of the brief.
