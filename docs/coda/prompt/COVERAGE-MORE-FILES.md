Read docs/coda/BRIEF.md.

# COVERAGE-MORE-FILES: Public files for the gaps of the coverage table

**Goal.** `docs/agenti/reader-coverage.md` lists what the corpus lacks: SCIEX 3200 QTRAP, enhanced scans (EMS, EPI, ER), MS3, multiple periods, IDA; Waters small DDA; Shimadzu with a reference mzML; and for 142 inputs a reference mzML made by msconvert. Collect public files (PRIDE, MassIVE, MetaboLights, Metabolomics Workbench, Zenodo) into the private data repository with a `_records_*.tsv` row each (source, accession, licence, checksum), and rerun the sweep.

**Needs the owner.** The cloud sessions cannot reach those sites: the downloads run on the owner's computer or after the environment's network list includes them. Reference mzML need msconvert on Windows, whose licence the owner accepts.

**Read first.** `docs/agenti/reader-coverage.md`, `tools/reader_coverage.py`.

**Done means.** (1) New records in the data repository, nothing heavy in this repo. (2) `tools/reader_coverage.py sweep` and `table --write` rerun; every new failure listed as a follow-up.

**Follow-ups.** Closing step of the brief.

**Out of scope.** Anything not named in the goal; defaults not named here.
