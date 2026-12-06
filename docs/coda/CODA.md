# Roadmap queue (CODA)

The queue of ready-to-run roadmap tasks: every row has a ready prompt file.

## How it works
1. One row is one task; the table below is in launch order, by impact: correctness, lost data, discoverability, the rest, follow-ups, the `raw` commands.
2. A row is launched by opening a chat titled `DEV <ID>` whose prompt is `Read docs/coda/prompt/<id>.md and do it`.
3. A row whose chat or PR is open is skipped. A task already implemented on main is a discoverability row (`FIND-*`), never dropped: find why the feature was not reached and fix that. The coordinator checks open chats and PRs; this file holds no running state.
4. At most the owner's global chat cap of worker chats is open at once, mzDraw included; Sonnet only.
5. A row whose `needs first` names ids is launched only after those rows are gone (merged); `chat:<ID>` is a chat started with an inline prompt, with no row (its PR deletes the token); `-` means it can start now.
6. A row with `needs owner decision: <what>` is not launched by the coordinator; the owner answers first.
7. A chat's PR deletes its row and `docs/coda/prompt/<id>.md`, deletes its id from the `needs first` cell of other rows, and adds one row plus one prompt per follow-up named in its PR body.
8. If the task turns out blocked or obsolete, the PR says so and still removes the row.
9. Every prompt starts with `Read docs/coda/BRIEF.md.` and is at most 3,500 B; ids are upper case words joined by hyphens, at most 24 characters.
10. `python3 tools/controlla_coda.py` checks all of this.

## Queue
| id | prompt file | needs first | notes |
|---|---|---|---|
| ROW-TRACES-HR-WINDOW | `docs/coda/prompt/ROW-TRACES-HR-WINDOW.md` | needs owner decision: the XIC window of a high-resolution row changes from 5 ppm to the 15 ppm of its summaries (new bytes) | follow-up of ROW-TRACES-AXIS: `row_traces/2` keeps 5 ppm on a high-resolution table while `row/2` summaries look in 15 ppm |
| PROV-PROOF-PER-FILE | `docs/coda/prompt/PROV-PROOF-PER-FILE.md` | needs owner decision: a detection proof naming each file changes single-file `prov/1` bytes | proof names the first file |
| APP-DOWNLOAD-INDEXED | `docs/coda/prompt/APP-DOWNLOAD-INDEXED.md` | needs owner decision: the app's saved mzML gains the `indexedmzML` wrapper (new bytes) | follow-up of DAD-DELAY-UI: app `nat2mzml` writes plain `<mzML>`, the CLI and the site indexed |
| ION-COUNTS-LABELS | `docs/coda/prompt/ION-COUNTS-LABELS.md` | needs owner decision: real-file facts (counts and format only, never names or data) | read the fill time of a trap scan and the Q1 scan time, step and range of `raw xic --ions` from `method/1`, once their labels are known |
| AUDIT-ACTOR-RECORD | `docs/coda/prompt/AUDIT-ACTOR-RECORD.md` | CATALOG-CAP-DRIFT | AUDIT-ACTOR-LOG follow-up: the run record gets its decisions (with `actor`) from the Flow session and `flow record --decisions FILE` (no room in the catalog now) |
| DRAW-LOAD-UNSAVED | `docs/coda/prompt/DRAW-LOAD-UNSAVED.md` | - | follow-up of ACCEPTED-STRUCTURE-SLOT: a second `TPDraw.load` with no edit in between asks «Your drawing is not saved» (seen in headless Chromium; reproduce first) |
| PROPOSAL-PICTURE-PLAIN | `docs/coda/prompt/PROPOSAL-PICTURE-PLAIN.md` | - | follow-up of ACCEPTED-STRUCTURE-SLOT: the assistant's proposals are drawn inside brackets with an empty change; draw them with the `plain` mode of `TPMOL.svg` |
| BIOTRANSFORMER-SITE | `docs/coda/prompt/BIOTRANSFORMER-SITE.md` | - | mzflow 19 follow-up: the site and the app write the BioTransformer input from the parent card and take its output on the Flow `imported` input |
| BIOTRANSFORMER-FORMAT | `docs/coda/prompt/BIOTRANSFORMER-FORMAT.md` | needs owner decision: the header line of one real BioTransformer output CSV (column names only, no data) | mzflow 19 follow-up: check the column aliases of the reader against a real output |
| RAW-VERSIONS | `docs/coda/prompt/RAW-VERSIONS.md` | needs owner decision: the version numbers of the owner's Thermo `.raw` files (format facts only) | mzflow 21: Thermo `.raw` versions beyond 57, 63, 64, 66 |
| NA-CELL-SNR | `docs/coda/prompt/NA-CELL-SNR.md` | needs owner decision: whether the `.mzfeat` table store gets a per-cell S/N column | AU-3: per-cell `snr` beside the state in the aligned CSV and the store |
| FILE-METHOD-FIELDS | `docs/coda/prompt/FILE-METHOD-FIELDS.md` | needs owner decision: counts and format facts of the real `.wiff` method streams (which field holds fill time and Q1 resolution, how many samples and experiments carry them), never file names or data | `file method`: decode fill time and Q1 resolution of `.wiff`; then write MS:1000927 in the mzML |
| APP-SIGN-NOTARISE | `docs/coda/prompt/APP-SIGN-NOTARISE.md` | needs owner decision: Apple Developer account and notarisation credentials, Windows signing service | sign and notarise the Mac app (and sign the Windows installer) of `app-prebuilt` in the same build |
| BROWSER-NOTICE-REAL | `docs/coda/prompt/BROWSER-NOTICE-REAL.md` | needs owner decision: a real Safari test needs Federico's Mac (and a Firefox install) | try the closable browser notice in real Safari and Firefox, not only Chromium with `?cap-off=` |
| AUDIT-UI-MENUS-LATER | `docs/coda/prompt/AUDIT-UI-MENUS-LATER.md` | needs owner decision: which parked item, one at a time | packages 5-12 of `docs/studies/UI_MENUS_STUDY.md` |
| CATALOG-CAP-DRIFT | `docs/coda/prompt/CATALOG-CAP-DRIFT.md` | needs owner decision: raising the 34,000 B guard, or shortening the catalog | S3: compact `commands --json` is 33,172 B; the test asserts 34,000, docs say 33,000 |
| FLOW-LABEL-IN-NAME | `docs/coda/prompt/FLOW-LABEL-IN-NAME.md` | - | FLOW-BUTTON-LABELS follow-up: a Flow button with a visible text has an `aria-label` that does not contain it (WCAG 2.5.3, axe `label-content-name-mismatch`; the axe step of `e2e_flow_meta_grid` is red) |
| RUN-DIGEST-REPORT | `docs/coda/prompt/RUN-DIGEST-REPORT.md` | needs owner decision: a `digest` key in `run-report/2` (`report.json`) changes its bytes in the site and the app | follow-up of RUN-DIGEST: only `flowrun/1` (CLI) carries the digest; a page run has no single value to compare |
| ITALIAN-SAVED-KEYS | `docs/coda/prompt/ITALIAN-SAVED-KEYS.md` | needs owner decision: saved keys change bytes | S4, rule: Italian keys `origine`, `tabella` in `flt.json`, `err.canali.unknown`, `error.grafo.smiles` |
| TRACE-DEFAULT-CAP | `docs/coda/prompt/TRACE-DEFAULT-CAP.md` | needs owner decision: a default `--n` for every trace changes the bytes of `trace chrom` without an opt-in | BIG-ANSWERS follow-up: `trace chrom` stays whole without `--n` (stderr hint only above 5,000 points) |
| ESTIMATE-PRESET-CURRENT | `docs/coda/prompt/ESTIMATE-PRESET-CURRENT.md` | needs owner decision: `current` of `estimate/1` changes bytes for plans that name a preset | INSTRUMENT-PRESETS follow-up: `estimate` shows the value a named preset writes as `current` with its source (`user` preset, `auto` measure) |
| MACOS-MIN-VERSION | `docs/coda/prompt/MACOS-MIN-VERSION.md` | - | OLD-PC-REQUIREMENTS follow-up: the `.dmg` declares macOS 10.13 but the page needs macOS 11 (Safari 16.4 WebKit) |
| CLI-PREBUILT-OLD-PCS | `docs/coda/prompt/CLI-PREBUILT-OLD-PCS.md` | - | OLD-PC-REQUIREMENTS follow-up: no prebuilt CLI for 64-bit Windows or Intel macOS; release and manual runs only |
| APP-OLD-PC-MEASURE | `docs/coda/prompt/APP-OLD-PC-MEASURE.md` | - | OLD-PC-REQUIREMENTS follow-up: the desktop app measured under 2 cores / 4 GB / slow CPU like the CLI |
| WIN7-LAB-PCS | `docs/coda/prompt/WIN7-LAB-PCS.md` | needs owner decision: support Windows 7/8.1 instrument PCs with a tier-3 CLI build, or not | OLD-PC-REQUIREMENTS follow-up: Windows 7/8.1 is below every floor (Rust, WebView2, browsers) |
| ARCHIVE-PACK-CLI | `docs/coda/prompt/ARCHIVE-PACK-CLI.md` | - | owner 6 Dec 2026 (permacomputing), CLI only by owner waiver: one deterministic ZIP per run with indexed mzML, CSV, mzTab-M, provenance, schemas, hashes and a README; catalog nearly full |
| CI-SOBER | `docs/coda/prompt/CI-SOBER.md` | - | owner 6 Dec 2026 (permacomputing): least total CI work per change (path selection, one site build per run, no double builds), no test or required check loosened |
| LIGHT-MODE-BATTERY | `docs/coda/prompt/LIGHT-MODE-BATTERY.md` | - | owner 6 Dec 2026 (permacomputing): Light mode (Auto on battery or save-data, On, Off) stops background warm-up and cache fill; site and app alike |
