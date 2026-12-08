# Roadmap queue (CODA)

The queue of ready-to-run roadmap tasks: every row has a ready prompt file.

## How it works
1. One row is one task; the table below is in launch order, by impact: correctness, lost data, discoverability, the rest, follow-ups, the `raw` commands.
2. A row is launched by opening a chat whose prompt is `Read docs/coda/prompt/<ID>.md and do it`, with the coordinator's authority note.
3. A row whose chat or PR is open is skipped. A task already implemented on main is a discoverability row (`FIND-*`), never dropped: find why the feature was not reached and fix that. The coordinator checks open chats and PRs; this file holds no running state.
4. At most the owner's global chat cap of worker chats is open at once, one interface chat at a time; the model is the project default unless the coordinator names one.
5. A row whose `needs first` names ids is launched only after those rows are gone (merged); `chat:<ID>` is a chat started with an inline prompt, with no row; `-` means it can start now.
6. A row with `needs owner decision: <what>` is not launched by the coordinator; the owner answers first.
7. A task PR does not touch this file or `docs/coda/prompt/`: its body has a `## Queue` section with the rows to remove (its own, its id in other rows' `needs first`) and the rows to add, one per concrete follow-up with its prompt text. After the merges, the queue is updated by a docs-only PR.
8. If the task turns out blocked or obsolete, the PR body says so and still lists the row to remove.
9. Every prompt starts with `Read docs/coda/BRIEF.md.` and is at most 3,500 B; ids are upper case words joined by hyphens, at most 24 characters.
10. `python3 tools/controlla_coda.py` checks all of this.

## Queue
| id | prompt file | needs first | notes |
|---|---|---|---|
| ROW-TRACES-HR-WINDOW | `docs/coda/prompt/ROW-TRACES-HR-WINDOW.md` | needs owner decision: the XIC window of a high-resolution row changes from 5 ppm to the 15 ppm of its summaries (new bytes) | follow-up of ROW-TRACES-AXIS: `row_traces/2` keeps 5 ppm on a high-resolution table while `row/2` summaries look in 15 ppm |
| PROV-PROOF-PER-FILE | `docs/coda/prompt/PROV-PROOF-PER-FILE.md` | needs owner decision: a detection proof naming each file changes single-file `prov/1` bytes | proof names the first file |
| ION-COUNTS-LABELS | `docs/coda/prompt/ION-COUNTS-LABELS.md` | needs owner decision: real-file facts (counts and format only, never names or data) | read the fill time of a trap scan and the Q1 scan time, step and range of `raw xic --ions` from `method/1`, once their labels are known |
| AUDIT-ACTOR-RECORD | `docs/coda/prompt/AUDIT-ACTOR-RECORD.md` | - | AUDIT-ACTOR-LOG follow-up: the run record gets its decisions (with `actor`) from the Flow session and `flow record --decisions FILE` (needs catalog room: launch after the catalog is shortened) |
| BIOTRANSFORMER-FORMAT | `docs/coda/prompt/BIOTRANSFORMER-FORMAT.md` | needs owner decision: the header line of one real BioTransformer output CSV (column names only, no data) | mzflow 19 follow-up: check the column aliases of the reader against a real output |
| RAW-VERSIONS | `docs/coda/prompt/RAW-VERSIONS.md` | needs owner decision: the version numbers of the owner's Thermo `.raw` files (format facts only) | mzflow 21: Thermo `.raw` versions beyond 57, 63, 64, 66 |
| NA-CELL-SNR | `docs/coda/prompt/NA-CELL-SNR.md` | needs owner decision: whether the `.mzfeat` table store gets a per-cell S/N column | AU-3: per-cell `snr` beside the state in the aligned CSV and the store |
| FILE-METHOD-FIELDS | `docs/coda/prompt/FILE-METHOD-FIELDS.md` | needs owner decision: counts and format facts of the real `.wiff` method streams (which field holds fill time and Q1 resolution, how many samples and experiments carry them), never file names or data | `file method`: decode fill time and Q1 resolution of `.wiff`; then write MS:1000927 in the mzML |
| APP-SIGN-NOTARISE | `docs/coda/prompt/APP-SIGN-NOTARISE.md` | needs owner decision: Apple Developer account and notarisation credentials, Windows signing service | sign and notarise the Mac app (and sign the Windows installer) of `app-prebuilt` in the same build |
| BROWSER-NOTICE-REAL | `docs/coda/prompt/BROWSER-NOTICE-REAL.md` | needs owner decision: a real Safari test needs Federico's Mac (and a Firefox install) | try the closable browser notice in real Safari and Firefox, not only Chromium with `?cap-off=` |
| AUDIT-UI-MENUS-LATER | `docs/coda/prompt/AUDIT-UI-MENUS-LATER.md` | needs owner decision: which parked item, one at a time | packages 5-12 of `docs/studies/UI_MENUS_STUDY.md` |
| RUN-DIGEST-REPORT | `docs/coda/prompt/RUN-DIGEST-REPORT.md` | needs owner decision: a `digest` key in `run-report/2` (`report.json`) changes its bytes in the site and the app | follow-up of RUN-DIGEST: only `flowrun/1` (CLI) carries the digest; a page run has no single value to compare |
| ITALIAN-SAVED-KEYS | `docs/coda/prompt/ITALIAN-SAVED-KEYS.md` | needs owner decision: saved keys change bytes | S4, rule: Italian keys `origine`, `tabella` in `flt.json`, `err.canali.unknown`, `error.grafo.smiles` |
| TRACE-DEFAULT-CAP | `docs/coda/prompt/TRACE-DEFAULT-CAP.md` | needs owner decision: a default `--n` for every trace changes the bytes of `trace chrom` without an opt-in | BIG-ANSWERS follow-up: `trace chrom` stays whole without `--n` (stderr hint only above 5,000 points) |
| ESTIMATE-PRESET-CURRENT | `docs/coda/prompt/ESTIMATE-PRESET-CURRENT.md` | needs owner decision: `current` of `estimate/1` changes bytes for plans that name a preset | INSTRUMENT-PRESETS follow-up: `estimate` shows the value a named preset writes as `current` with its source (`user` preset, `auto` measure) |
| WIN7-LAB-PCS | `docs/coda/prompt/WIN7-LAB-PCS.md` | needs owner decision: support Windows 7/8.1 instrument PCs with a tier-3 CLI build, or not | OLD-PC-REQUIREMENTS follow-up: Windows 7/8.1 is below every floor (Rust, WebView2, browsers) |
| CLI-MAX-RUNTIME | `docs/coda/prompt/CLI-MAX-RUNTIME.md` | - | mzmine 4.11 `--max-runtime`: opt-in time limit for long CLI runs, clean stop at a step boundary, own exit code, resume from the cache |
| QC-RSD-COLUMNS | `docs/coda/prompt/QC-RSD-COLUMNS.md` | - | mzmine 4.11 QC RSD columns: opt-in per-row QC RSD of area, height and normalised area, same value as the `qc_cv_max` filter |
| NORM-MULTI-ISTD | `docs/coda/prompt/NORM-MULTI-ISTD.md` | - | mzmine 4.11 standard normaliser: several internal standards by nearest RT, median-centred factors, read-only standard proposal; `istd` bytes unchanged |
| PARAM-OPTIMIZE | `docs/coda/prompt/PARAM-OPTIMIZE.md` | CLI-MAX-RUNTIME | mzmine 4.11 parameter optimisation: `estimate --optimize` scores a small grid around the measured values, prints every trial; needs catalog room |
| MCP-SERVER | `docs/coda/prompt/MCP-SERVER.md` | - | AU-11, owner's go 7 Dec 2026 (mzmine 4.11 mzassist): `mzlab-cli mcp` stdio server, tools generated from `commands/1`, propose-review-execute, `--share` level fixed at start |
| THREADS-ALL-CORES | `docs/coda/prompt/THREADS-ALL-CORES.md` | - | desktop and CLI thread caps ("cores - 1, at most 4") follow the cores and the memory budget; measure on 8+ cores |
| APP-TIMES-REAL-WINDOW | `docs/coda/prompt/APP-TIMES-REAL-WINDOW.md` | - | start and open times of the real window printed on every OS by the smoke test |
| INDEX-KEEP-NATIVE | `docs/coda/prompt/INDEX-KEEP-NATIVE.md` | - | follow-up of PR 4239: kept indexes also for samples of vendor files |
| CACHE-SHARED-CLI | `docs/coda/prompt/CACHE-SHARED-CLI.md` | - | one index and mzML cache, one key, for the app and `mzlab-cli` |
| INDEX-ONE-FILE-PARALLEL | `docs/coda/prompt/INDEX-ONE-FILE-PARALLEL.md` | - | study, then build: one large file indexed on several cores, same `.mzidx` bytes |
| VERSION-FREE-FIXTURES | `docs/coda/prompt/VERSION-FREE-FIXTURES.md` | - | release cadence: a version bump touches only the version files, no fixture regenerated |
| RELEASE-NOTES-FROM-PRS | `docs/coda/prompt/RELEASE-NOTES-FROM-PRS.md` | - | release cadence: `## Changelog` line in each PR, notes and next version built from merged PRs (read PR 4319 first) |
| RELEASE-CHECKLIST-MINOR | `docs/coda/prompt/RELEASE-CHECKLIST-MINOR.md` | - | release cadence: hand checklist only for X.Y.0, patches pass on the automatic gate |
| VERSION-DEV-SUFFIX | `docs/coda/prompt/VERSION-DEV-SUFFIX.md` | - | release cadence: dev builds print `X.Y.Z+commit` in citation, reports, `--version --json`, About; `.wasm` bytes unchanged |
| RELEASE-WEEKLY | `docs/coda/prompt/RELEASE-WEEKLY.md` | VERSION-FREE-FIXTURES, RELEASE-NOTES-FROM-PRS, RELEASE-CHECKLIST-MINOR | release cadence: Monday release if new PRs and the night is green, bump PR from a scheduled Claude session |
| SWH-SAVE-AUTO | `docs/coda/prompt/SWH-SAVE-AUTO.md` | RELEASE-NOTES-FROM-PRS | release cadence: Software Heritage save request after each published release |
| CITATION-PREFERRED | `docs/coda/prompt/CITATION-PREFERRED.md` | needs owner decision: the DOI of the preprint (planned 15 Jan 2027) | `preferred-citation` to the paper in CITATION.cff and the citation line |
| APP-UPDATE-BACKGROUND | `docs/coda/prompt/APP-UPDATE-BACKGROUND.md` | - | app update like TeamViewer: background download, "Ready to install" box with bar and "Install and relaunch" (interface) |
| APP-UPDATE-STATUS-CHIP | `docs/coda/prompt/APP-UPDATE-STATUS-CHIP.md` | APP-UPDATE-BACKGROUND | app update: lasting "New version available" chip at the bottom (interface) |
| APP-UPDATE-SAFE-RELAUNCH | `docs/coda/prompt/APP-UPDATE-SAFE-RELAUNCH.md` | APP-UPDATE-STATUS-CHIP | app update: wait for running jobs, reopen the same files after relaunch |
| APP-UPDATE-ON-QUIT | `docs/coda/prompt/APP-UPDATE-ON-QUIT.md` | APP-UPDATE-SAFE-RELAUNCH | app update: optional install on close, off by default |
