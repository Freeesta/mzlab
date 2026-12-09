Read docs/coda/BRIEF.md.

# HALO-HOMOLOG-GROUPS: Cl/Br groups and CH2/CF2 homologous series

**Goal.** Find, in a high-resolution feature table, the rows whose isotope pattern says chlorine or bromine (count and confidence from the M+2/M+4 ratios and mass defects) and the families that differ by CH2 or CF2 (same RT trend, mass step within ppm, monotonic RT). KMD series exist (`table.kmd`); the Cl/Br groups do not. Useful for PFAS and halogenated TPs. Every call shows its evidence (ratios, ppm, members); nothing is dropped. One of the ten proposals of the external HRMS audit (A) of December 2026 (`docs/studies/HRMS_AUDIT_2026_12.md`); owner's yes of 9 December 2026.

**Read first.** `docs/agenti/stat.md`, `docs/agenti/ion-groups.md`, `crates/mzlab-core/src/isoscore.rs`, `docs/studies/HRMS_AUDIT_2026_12.md`.

**Done means.** a step and CLI route with schema, parity site, app, CLI on a synthetic table (invented Cl2, Br1 and a CF2 series of 5 members); `commands --find "halogen" --json` finds it; catalog guards unchanged. `python3 tools/pre_pr.py` green.

**Out of scope.** Formula assignment; changing `table.kmd`.

**Follow-ups.** Closing step of the brief.
