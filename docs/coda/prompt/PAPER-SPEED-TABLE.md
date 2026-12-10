Read docs/coda/BRIEF.md.

# PAPER-SPEED-TABLE: times and memory of mzLab, msconvert and ThermoRawFileParser on the same files

**Goal.** `tools/valida/speed_table.py ITEM... --tools mzlab-cli,site,msconvert,trfp --runs 5 --out speed.json` measures, on reference-library items and public files, wall time and peak memory of: opening and indexing (`mzlab-cli file index`), conversion to indexed mzML (`mzlab-cli file convert`), the same two steps in the built site (Chromium headless, as `tools/bench_open.py` does), msconvert (`--mzML --zlib`, ProteoWizard Docker image) and ThermoRawFileParser (Thermo files only). It writes median and range per file and tool, file size, number of spectra, and the machine (CPU, cores, RAM, OS, disk) and tool versions, plus a CSV for PAPER-FIGURES.

**Why.** Paper study of 10 Dec 2026: AlphaTims and MZmine 3 report times with the hardware and repeated runs; the draft has one time on one file. Reviewers will ask how fast a reader without vendor code is, and whether the browser is usable on large files.

**Read first.** `tools/bench_cold.py` (cold and warm runs, hashes; reuse it, do not write a second timer), `tools/bench_open.py`, `tools/bench_raw.py`, `docs/agenti/reference-library.md`, `grep -n 'bench' docs/agenti/INDICE.md`.

**Scope.**
- Each external tool is optional: missing tool = column skipped and the reason printed, never an error. The script never installs or downloads a tool.
- Cold and warm runs as in `bench_cold.py`; the median of `--runs` is the reported value; every automatic choice is printed and kept in the JSON.
- Times, sizes, memory and hashes only; no value read from the data.
- msconvert runs in Docker, which the cloud may not have: then this row's real run happens on the owner's Mac; the tool and its tests land in the cloud first.

**Done means.** 1. Tests with fake tool commands (scripts that sleep and print) pin the JSON keys, the median and the skip of a missing tool. 2. One run in the cloud on two library items with mzlab-cli and the site, numbers in the PR body. 3. `python3 tools/pre_pr.py` green.

**Out of scope.** Making mzLab faster; drawing the figure (PAPER-FIGURES).

**Follow-ups.** Closing step of the brief; a row for the owner's Mac run with msconvert if Docker is missing.
