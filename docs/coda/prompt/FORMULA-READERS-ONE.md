Read docs/coda/BRIEF.md.

# FORMULA-READERS-ONE: one formula and adduct reader in the engine

**Needs first.** FORMULA-GRAMMAR merged.

**Goal.** Besides `elements::parse_formula` (+ `parse_formula_lenient`, `parse_formula_any`), the engine has hand-written formula readers (`mzlab-feat/src/import/chem.rs::formula_mass`, `attributio/review/adduct.rs::formula_mass`) and about eight ways to read an adduct (`import/chem.rs::adduct_delta`/`norm_adduct`, `attributio/review/adduct.rs::parse_adduct`, `chem/sdf.rs::adduct_shift`, `mzlab-lib/src/specexport.rs::adduct_shift`, `export_inclusion.rs::adduct_shifts`, `polarity_pair/params.rs`, `flow_screen_suspects/mod.rs::adducts_for`, `composition::adduct_atoms`). Move them onto the common reader one by one.

**Rules.** Byte-for-byte the same outputs: run golden, parity and fixture tests; where a reader accepted something the common one does not (or the opposite), keep the old behaviour behind a small named adapter and say so in the PR. Never loosen a test. One commit per replaced reader, so a regression is easy to find.

**Read first.** `docs/agenti/xic-discard.md`, the readers named in the goal.

**Done means.** Readers listed above gone or thin wrappers; a short table in the PR (reader → replaced by → tests that cover it).

**Out of scope.** Anything not named in the goal; defaults not named here.

**Follow-ups.** Closing step of the brief.
