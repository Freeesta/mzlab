Read docs/coda/BRIEF.md.

# MZMLB-READ: read mzMLb (mzML inside HDF5)

**Goal.** mzMLb (Bhamber et al. 2021, J. Proteome Res. 20:172) stores the mzML XML in one HDF5 dataset and each binary array type in its own chunked, compressed dataset. Little adopted, but MSConvert writes it and some archives hold it. Read it in the app and the CLI; the site if the size allows.

**Read first.** `docs/studies/MZML_ANY_FILE_STUDY.md`, `docs/agenti/readers-open.md`, the mzMLb specification (HUPO-PSI/mzMLb on GitHub), the test files `20150710_3um_AGP_001_29_30.mzMLb` (mobiusklein/ms_deisotope tests) and those of HUPO-PSI/mzMLb.

**Do.** First measure: a pure-Rust HDF5 reader for the subset mzMLb uses (superblock, B-tree v1/v2, chunked datasets, deflate and blosc filters) versus a crate; report size and risk in the PR before building the whole. The XML part goes through the existing mzML head reader; arrays from their datasets by offset. If the site cannot carry it, state the technical limit in the PR and give the site "convert with the app" in the refusal hint.

**Done means.** The public mzMLb files open with the counts of their mzML twins in app and CLI; site status stated.

**Out of scope.** Writing mzMLb.

**Follow-ups.** Closing step of the brief.
