Read docs/coda/BRIEF.md.

# FEAT-COMPARE-MIX: high-resolution features against MZmine and MS-DIAL on a public mixture of standards

**Goal.** Choose one public high-resolution LC-MS dataset of a mixture of known standards (MetaboLights, MassIVE or Zenodo, open licence, Orbitrap `.raw` or mzML, at least 20 compounds with formula and expected RT or a published feature list). Run mzLab feature detection with default parameters, MZmine (current batch file in the repository) and MS-DIAL (exported parameters), then compare each table with the known compounds: found or not (m/z within 5 ppm, RT window as a parameter), m/z error, peak height and area correlation between tools, features found by only one tool. Script `tools/valida/feat_vs_tools.py`, output `report.json` and `report.md`.

**Why.** Paper study of 10 Dec 2026: the draft lists this as a limitation, and every journal reviewer of a feature-detection tool asks for it (automRm compared with four tools, MZmine papers with others). It is needed for the journal version, not for the preprint.

**Read first.** `tools/validate_feat.py` (it already takes `--mzmine table.csv`), `tools/valida/abbina.py` and `metriche.py`, `docs/agenti/mzfinder-validation.md`, `grep -n 'feature' docs/agenti/INDICE.md`.

**Scope.**
- Reuse the matching and metrics of `tools/valida/`; do not write a second matcher.
- MZmine and MS-DIAL are inputs (their exported tables and parameter files, kept with the dataset accession); the script never runs them. Their runs and the download happen on the owner's Mac if the cloud cannot reach the data sites.
- Public data only; the dataset accession, licence and file hashes go in the report.
- mzLab parameters stay the defaults; a second run with tuned parameters is allowed only if both are reported.

**Done means.** 1. Tests on synthetic tables with a known truth. 2. Column names of MZmine and MS-DIAL exports are aliases in one table, with a clear error naming a missing column. 3. Same input, same `report.json` bytes. 4. `python3 tools/pre_pr.py` green.

**Out of scope.** Changing mzLab's feature detection; if the comparison shows a real error, open a follow-up row.

**Follow-ups.** Closing step of the brief.
