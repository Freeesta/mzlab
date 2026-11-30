Read docs/coda/BRIEF.md.

# FORMULA-NEG-MULTI: `formula.ms1` searches a multiply charged anion as a cation

**Goal.** A feature with charge above 1 in negative mode is searched with the electron mass on the right side, so its true formula is found at its true error.

**Why.** AUDIT-A, S1, reproduced on `origin/main` fef1f149. `search` in `crates/mzlab-feat/src/untargeted/formula_id.rs:210-212` does `let ion = if z > 1 { "[M]+" } else { o.ion.as_str() };` whatever the polarity. `compose` takes the sign from the ion (`crates/mzlab-core/src/composition.rs:466-469`) and builds the target as `mz * |z| + z * ELECTRON` (`:492`), so an anion is shifted by 2 x z electron masses: at z = 2 that is 0.00219 Da, 5.35 ppm at m/z 205. Measured with ion `[M-H]-`, z = 2, 5 ppm: the ion C16H26O12 at m/z 205.07176 gives 0 candidates (true formula lost), C8H10O6 gives 0, C30H40O14 at m/z 312.12145 is found at 3.515 ppm with mass term 0.5034; the positive twin is found at 0 ppm with mass term 1.0. `"[M]-"` already exists (`composition.rs:96-97`).

**Read first.** `crates/mzlab-feat/src/untargeted/formula_id.rs` (`search`, `Opts`), `crates/mzlab-core/src/composition.rs` (the ion table and `compose`), `crates/mzlab-feat/src/flow_formula_ms1.rs`; `grep -n 'formula' docs/agenti/INDICE.md`.

**Done means.** 1. Reproduce first: a test that searches the exact m/z of a known ion formula at z = 2 with a negative `ion`, asserting the formula is in the candidates with an error under 0.01 ppm and mass term 1.0; it fails today. 2. The ion of a charge above 1 follows the polarity of the ion the user set (`[M]-` for an anion); the same test at z = 3. 3. Positive mode and z = 1 keep their bytes (golden unchanged). 4. The candidate JSON names the ion that was searched, so the user sees it (if it already does, assert it in the test). 5. One Flow-level test: `formula.ms1` on a synthetic negative table with one charge-2 row. 6. Parity site (.wasm) = app = CLI on that table, the wasm leg failing, not skipping, in CI; module size before and after in the PR body.

**Out of scope.** Adduct atoms of multiply charged ions (the formulas stay those of the ion), `formula.ms2`, the charge assignment itself (row IONNET-CHARGE2).

**Follow-ups.** Closing step of the brief.
