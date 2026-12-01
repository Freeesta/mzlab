Read docs/coda/BRIEF.md.

# CATALOGUE-FOSETYL: fosetyl in the built-in list

**Goal.** Add fosetyl (and say how fosetyl-aluminium finds it) as the ion that is measured, the ethyl phosphonate anion C2H6O3P- (m/z 109.006, `[M]-`), with a PubChem-backed or otherwise sourced formula, SMILES, InChIKey and charge -1.

**Why.** It is a common EU monitoring analyte, found as the anion; a search for it finds nothing today. PubChem's "Fosetyl" (CID 6328134) is a protonated cation (C2H6O3P+), its neutral form (CID 6857927) is a metaphosphate ester, and fosetyl-aluminium (CID 6328269) is a multi-component record, so `tools/download_env_compounds.py` cannot take any of them.

**Read first.** `grep -n 'molecules' docs/agenti/INDICE.md`, then `docs/agenti/molecules.md` (how an ion is listed); `tools/download_env_compounds.py`, `tools/generate_molecules.py` (`ion_adduct` gives `[M]-` for charge -1).

**Already on main (checked 30 Nov, re-check before coding).** The charged records of the catalogue (diquat, chlormequat, ...); the generator and `list` already handle a negative charge, but no record uses it yet and the screening page offers only the positive ion checkbox.

**Done means.** 1. Decide the source of the anion with the coordinator (a PubChem record of the anion if one exists, else a row with hand-given descriptors that the test checks against the formula and mass; say so in the docs). 2. The record added with `charge` -1 and `[M]-`, name in the must-have test. 3. The negative ion reachable in the screening page (a `[M]-` choice, only for negative-mode runs) and in the CLI, with a test. 4. Docs.

**Out of scope.** Other anionic pesticides (phosphonic acid, TFA); user-added compounds.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
