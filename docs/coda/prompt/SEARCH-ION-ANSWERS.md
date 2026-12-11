Read docs/coda/BRIEF.md.

# SEARCH-ION-ANSWERS: the search box reads ions

**Goal.** One chat, one PR, 3 parts that touch the same files (they were separate rows until 11 Dec 2026). Each part's full text (files, measures, done criterion) is in `docs/coda/parti/SEARCH-ION-ANSWERS.md`; read it first.

1. **SEARCH-NAME-ADDUCT**: Today a formula with an adduct (`C15H12N2O+Na`) gives the ion, and a name (`carbamazepine`) gives its XIC at `[M+H]+` only. Let names and SMILES take an adduct and the charge, as typed by a chemist: - `carbamazepine M+Na`, `[M+Na]+ carbamazepine`, `M+Na carbamazepine` -> name, formula, m/z of that ion, XIC, pattern, table rows; - `carbamazepine 2M+H`, `... M+2H` once FORMULA-GRAMMAR is merged (same grammar); - `caffeine` alone -> the common adducts of the polarity of the files (as a formula does), not only `[M+H]+`; - a SMILES (`CC(=O)Oc1ccccc1C(=O)O`) -> its formula (the engine's `smiles` reader used by Draw) and the same rows as the formula, with a "from SMILES" chip; - two names that tie -> both rows, never a silent choice.
2. **SEARCH-MS2-FORMULA**: `frag C7H7+` and `nl CO2` in the search box and `raw ms2 find --product/--loss` accept formulas, read by the common reader `read/1`, and send numbers to `op=find`.
3. **SEARCH-MZ-IN-SPECTRUM**: The last paragraph of SEARCH-MZ-WHERE was left out. With a spectrum panel open, a typed m/z (or formula ion) also says whether the spectrum holds it: "in this spectrum: 305.1229 (-1.6 ppm), 12 % of base peak", or "not in this spectrum".

**Read first.** `docs/coda/parti/SEARCH-ION-ANSWERS.md`, then the files and area docs each part names.

**Done means.** Every part is done as its own text says, or the PR body closes it with the evidence (already on main, blocked, obsolete). One push when green locally; `python3 tools/pre_pr.py` green.

**Out of scope.** Anything the parts do not name.

**Follow-ups.** Closing step of the brief: `Remove: SEARCH-ION-ANSWERS`.
