Read docs/coda/BRIEF.md.

# SITE-READ-DIRECT: the site reads Waters, Bruker, Agilent LC/MS and Shimadzu without an mzML in OPFS

**Goal.** In the site only Thermo `.raw` and the `aperti` family are read through the engine's external reader (`famigliaEsterna` in `mzlab/web/lettore-esterno.js`). A Waters folder, a Bruker `.d`, an Agilent LC/MS `.D` and a Shimadzu file still go through `moduloToMzml`: the module writes a whole mzML into OPFS, the engine copies and indexes it (about twice the source on disk, and the import reads everything twice). Every readers module already exports the session interface (`Sessions`, `open`, `index`, `scan_parts`, `scan_extra`), and since PR #4540 the session carries the extras of a scan, so the engine can write the same mzML and rows as the app. Open these families through the session, one family per PR, Waters first.

**Read first.** `docs/agenti/readers-module.md` (rule R, external reader), `docs/agenti/parity.md` (row "Direct reading without mzML"), `docs/agenti/native-reading.md` (Thermo), `crates/mzlab-wasm/src/natives.rs` (`Members::open_fs`), `mzlab/web/lettori-famiglie.js`.

**Choices.** What "Download .mzML" does for these families (today the stored mzML is served; with direct reading it is written on demand by the module's `to_mzml_with`, as for `.wiff`). SRM traces: `open_bare` leaves them to the engine; check the Waters MRM functions and the DAD/analog channels reach the page as today.

**Done means.** For the family: a test like `crates/mzlab-lettori/tests/external_parity.rs` (session = linked reader, mzML and rows byte for byte, synthetic folder); the existing e2e of the family green with no mzML left in OPFS (`e2e_impronta_opfs` style check); OPFS bytes and import time before and after in the PR body; module sizes in the PR body. `python3 tools/pre_pr.py` green.

**Out of scope.** The desktop app (already direct). The other families in the same PR.

**Follow-ups.** One row per family left. Closing step of the brief.
