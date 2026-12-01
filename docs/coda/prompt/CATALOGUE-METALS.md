Read docs/coda/BRIEF.md.

# CATALOGUE-METALS: metal dithiocarbamate fungicides in the built-in list

**Goal.** Add ziram, propineb, maneb, zineb and mancozeb to `mzlab/chem/env_compounds.csv` and so to the built-in catalogue, as neutral complexes with the formula PubChem gives (ziram C6H12N2S4Zn, maneb C4H6MnN2S4, mancozeb C8H12MnN4S8Zn) and their m/z.

**Why.** They are common in EU monitoring. `tools/download_env_compounds.py` refuses them (multi-component SMILES, `Zn+2`/`Mn+2` next to the ligand), and the formula engine has no mass for Zn and Mn (`MASS` in `crates/mzlab-core/src/elements.rs` stops at Se), so a record with them is `error.molecules.badFormula`.

**Read first.** `grep -n 'molecules' docs/agenti/INDICE.md`, then `docs/agenti/molecules.md`; `docs/agenti/wasm-caps.md` before touching the element table; `mzlab/chem/elements.py` (the Python reference must give the same masses).

**Already on main (checked 30 Nov, re-check before coding).** Charged species are in the catalogue (`charge` column of `env_compounds.csv`, `[M]+` adducts, `list` answers them); `nuclides.rs` already has the Zn and Mn isotopes.

**Done means.** 1. Zn and Mn (monoisotopic 64Zn, 55Mn) in the Rust element table and the Python reference, with a parity test; nothing else in the output of existing formulas changes. 2. The five names added with PubChem descriptors (allow a multi-component SMILES only for a net-neutral complex, named in `query`), in the must-have test. 3. `.wasm` growth measured by the CI and inside the rule of `docs/agenti/wasm-caps.md`; the adducts that fit a neutral complex. 4. Docs.

**Out of scope.** Other metals, polymeric forms (maneb and mancozeb are listed as their PubChem repeat unit).

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
