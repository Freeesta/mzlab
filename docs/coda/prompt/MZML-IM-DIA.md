Read docs/coda/BRIEF.md.

# MZML-IM-DIA: the PSI best practices for ion mobility and DIA in mzML (rc 2026)

**Goal.** The PSI proposal "mzML best practices for encoding IM-MS and DIA data" (version 1.0.0rc, out for review June 2026, linked from psidev.info/mzml; already partly in ProteoWizard) adds terms, not schema changes, plus new compressions aimed at ion mobility data. mzLab reads and writes mzML following it.

**Read first.** The proposal document and the latest PSI-MS OBO (HUPO-PSI/psi-ms-CV), `docs/studies/MZML_ANY_FILE_STUDY.md`, `docs/agenti/mzml-matrix.md` (mobility array read but unused), the mobility items of `crates/mzlab-core/src/mzml.rs` (`Item::Mobility`), the timsTOF and Waters readers (what mobility they give), `mzmlwrite/`.

**Do.** 1. A table in the PR: every term and layout of the proposal (frames vs flattened spectra, mobility arrays and units, DIA isolation windows and their groups, the new compressions) against what mzLab reads and writes. 2. Read every layout (MSConvert's IM output for timsTOF and Waters SONAR/HDMSE as references from the library, `tools/library.py`). 3. Write mzML the way the proposal says when the source has mobility or DIA windows, same bytes site, app, CLI. 4. The new compressions: coordinate with `MZML-ZSTD` (the zstd terms) and add any other the proposal names.

**Done means.** The table complete; an MSConvert IM/DIA mzML reads with its mobility and windows; mzLab's own output follows the proposal and passes `MZML-OUT-VALIDATE`.

**Out of scope.** mzMLb; vendor mobility readers beyond what the mzML needs.

**Follow-ups.** Closing step of the brief.
