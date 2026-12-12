Read docs/coda/BRIEF.md.

# MZML-CORPUS-SWEEP: a tool that sweeps public mzML against an independent reader

**Goal.** Turn the sweep of public mzML files (no study document yet: write the method, sources and traps in `docs/agenti/reader-coverage.md` as you go) into `tools/mzml_corpus.py`: fetch the public mzML test files of HUPO-PSI/mzML, OpenMS, pymzML, pyteomics, MZmine, ms_deisotope and psims at pinned commits (GitHub only; blobless clone plus checkout of the listed paths, never `git ls-tree -l` on a blobless clone: it fetches blob by blob), run `mzlab-cli file info --json`, `file channels`, `estimate`, `file validate`, read each with pyteomics (optional: psims, lxml, pynumpress) in a subprocess (pynumpress can abort), and write `docs/mzml-corpus.md` (generated): one row per file with exit, key, counts and the reference counts, items summed over their parts (MS1 pos/neg, MS2, MS3).

**Read first.** `docs/agenti/reader-coverage.md` (the vendor-file twin of this tool: `tools/reader_coverage.py`).

**Rules.** No file stored in the repo (licences and size): a cache folder outside it. The expected outcome of each file lives in a small JSON next to the tool (`expected` = reads / damaged / refused with KEY), so a change shows as a diff; the tool exits 1 when a file moves from read to refused.

**Done means.** One command rebuilds the table; the README of the tool says how; optionally a weekly workflow (manual dispatch first, runner time measured).

**Out of scope.** Fixing what the table shows (its own rows).

**Follow-ups.** Closing step of the brief.
