# Roadmap queue (CODA)

The queue of ready-to-run roadmap tasks. The coordinator never has to remember what to open next: every row has a ready prompt file.

## How it works
1. One row is one task; the table below is in launch order, by impact: correctness, lost data, discoverability, the rest, follow-ups, the `raw` commands.
2. A row is launched by opening a chat titled `DEV <ID>` whose prompt is `Read docs/coda/prompt/<id>.md and do it` (so a forgotten coordinator loses nothing).
3. A row whose chat or PR is open is skipped. A task already implemented on main is a discoverability row (`FIND-*`), never dropped: the task is to find why the feature was not reached and fix that. The coordinator checks open chats and PRs; this file holds no running state, so it never needs a push to `main`.
4. At most the owner's global chat cap of worker chats is open at once, mzDraw included (the coordinator holds the current number); Sonnet only. Chats started with an inline prompt have no row; the PR of each is named below as `chat:<ID>`.
5. A row whose `needs first` names ids is launched only after those rows are gone (merged); `chat:<ID>` is a running chat with no row: wait for its PR to merge (its PR deletes the token); `-` means it can start now.
6. A row with `needs owner decision: <what>` is not launched by the coordinator; the owner answers first.
7. A chat's PR deletes its row and `docs/coda/prompt/<id>.md`, deletes its id from the `needs first` cell of other rows, and adds one row plus one prompt per follow-up named in its PR body. The queue is therefore always current at merge.
8. If the task turns out blocked or obsolete, the PR says so and still removes the row.
9. Every prompt starts with `Read docs/coda/BRIEF.md.` (the shared rules) and is at most 3,500 B; ids are upper case words joined by hyphens, at most 24 characters.
10. `python3 tools/controlla_coda.py` checks all of this (it also runs inside `python3 tools/controlla.py`).

## Queue
| id | prompt file | needs first | notes |
|---|---|---|---|
| FLOW-RUN-LOCK | `docs/coda/prompt/FLOW-RUN-LOCK.md` | - | S1: two `flow run` on one `--out` end with exit 0 and a wrong table |
| PEAK-TABLE-WINDOWS | `docs/coda/prompt/PEAK-TABLE-WINDOWS.md` | - | S1: `peak table --windows W --columns` drops every row, exit 0 |
| EDGES-AREA-ENGINE | `docs/coda/prompt/EDGES-AREA-ENGINE.md` | - | audit C, S1: manual area and height, the page clamps the baseline at 0 and the engine does not |
| KMD-SERIES-MULTIPLE | `docs/coda/prompt/KMD-SERIES-MULTIPLE.md` | - | audit C, S1: a Kendrick series rounds any spacing to "1 unit" (a +NO ladder is a perfect CF2 series) |
| LIB-JS-FALLBACK | `docs/coda/prompt/LIB-JS-FALLBACK.md` | needs owner decision: remove the JavaScript library engine or make it equal to Rust | audit C, S1: the JavaScript library search scores differently from Rust |
| E2E-SKIP-COUNTS-GREEN | `docs/coda/prompt/E2E-SKIP-COUNTS-GREEN.md` | - | audit C: `verifica.py` counts an e2e script that prints SKIP as passed (49 scripts) |
| PYTEST-WASM-SKIP-CI | `docs/coda/prompt/PYTEST-WASM-SKIP-CI.md` | - | audit C: 38 pytest wasm legs skip in CI when a tool or build is missing |
| TEST-NEVER-RUN | `docs/coda/prompt/TEST-NEVER-RUN.md` | - | audit C: the RDKit site reference and the openpyxl check never run in CI |
| GOLDEN-CHECK-LENGTHS | `docs/coda/prompt/GOLDEN-CHECK-LENGTHS.md` | - | audit C: `golden.py --verify` pairs lists with `zip` and misses lost traces |
| PAGES-GATE-NO-RUN | `docs/coda/prompt/PAGES-GATE-NO-RUN.md` | - | audit C: the deploy gate closed on a green commit ("no push run") |
| AUDIT-C-LOW | `docs/coda/prompt/AUDIT-C-LOW.md` | - | audit C: queue the eight parked S3, S4 and rule findings when the file has room (list in the prompt) |
| FORMULA-MS1-WIRING | `docs/coda/prompt/FORMULA-MS1-WIRING.md` | - | S2: `formula.ms1` fails on the `.mzfeat` and `.mzidx` of its own plan |
| PEAK-AREA-DEFS | `docs/coda/prompt/PEAK-AREA-DEFS.md` | - | S2: one window, two `area` and S/N from `peak auto-lr` and `peak table` |
| CLI-ERROR-NEXT-STEP | `docs/coda/prompt/CLI-ERROR-NEXT-STEP.md` | - | S2: five errors name the wrong cause or no next step |
| AUDIT-CLI-LOW | `docs/coda/prompt/AUDIT-CLI-LOW.md` | - | CLI audit: queue the 13 parked S3 and S4 findings when the file has room |
| NUMPRESS-PARAM-GROUPS | `docs/coda/prompt/NUMPRESS-PARAM-GROUPS.md` | - | S1: a numpress mzML loses MS level, polarity and precision that live in a param group |
| MZML-DAD-TERMS | `docs/coda/prompt/MZML-DAD-TERMS.md` | - | S1: the optical rows and the trace unit of an mzML still search `accession="..."` in the raw text (param groups, single quotes) |
| AGILENT-CAL-ORDINAL | `docs/coda/prompt/AGILENT-CAL-ORDINAL.md` | - | S1: Agilent Q-TOF, every scan after a dropped record takes the mass calibration of the scan before |
| SPECTRUM-CELL-MZ | `docs/coda/prompt/SPECTRUM-CELL-MZ.md` | - | S1: a spectrum cell with zero or negative summed intensity comes back at m/z 0 or 1e27 (engine; drop if AUDIT-A has it) |
| CENTROID-WRAP-FORWARD | `docs/coda/prompt/CENTROID-WRAP-FORWARD.md` | - | S1 (read, not run): the centroiding reader wrapper forwards no DAD, unindexed or not-carried method |
| WATERS-IDX-AMBIGUOUS | `docs/coda/prompt/WATERS-IDX-AMBIGUOUS.md` | - | S1: Waters, an unknown mark byte with a row count multiple of 15 reads a whole function as 0 scans |
| NORM-UNSCALED-CELLS | `docs/coda/prompt/NORM-UNSCALED-CELLS.md` | - | AUDIT-A S1: a file with no normalisation factor (blank without the internal standard) is written as area 0 and read as a clean blank |
| PEAK1D-SPIKE-SPAN | `docs/coda/prompt/PEAK1D-SPIKE-SPAN.md` | - | AUDIT-A S1: one spike makes `peak1d::peaks` drop the real peaks of the trace (`chrom.transitions`, DAD peaks) |
| ROW-TRACES-HR-WINDOW | `docs/coda/prompt/ROW-TRACES-HR-WINDOW.md` | needs owner decision: the XIC window of a high-resolution row changes from 5 ppm to the 15 ppm of its summaries (new bytes) | follow-up of ROW-TRACES-AXIS: `row_traces/2` keeps 5 ppm on a high-resolution table while `row/2` summaries look in 15 ppm |
| PROV-FILE-ESTIMATES | `docs/coda/prompt/PROV-FILE-ESTIMATES.md` | - | AUDIT-A S1: `prov/1` records the estimated floor and mass defect of the first file only; the other files used their own |
| MZML-TAG-WHITESPACE | `docs/coda/prompt/MZML-TAG-WHITESPACE.md` | - | S2: a valid mzML with a newline after `<spectrum` is refused; uncapped index-list read |
| READER-CRAFTED-INPUT | `docs/coda/prompt/READER-CRAFTED-INPUT.md` | - | S2: four panics (Waters, Bruker, mzML, numpress) and an Agilent xsd hang on cut or crafted files; seeds |
| FLOW-RECORD-ROLES | `docs/coda/prompt/FLOW-RECORD-ROLES.md` | - | S2: `flow record` refuses every run whose plan has a samples, design or library input |
| CLI-CONTRACT-EDGES | `docs/coda/prompt/CLI-CONTRACT-EDGES.md` | - | S2: non-UTF-8 argument ends in signal 134, unbounded `--workers`, exit 0 on missing input, and five more |
| APP-CONV-PARTIAL | `docs/coda/prompt/APP-CONV-PARTIAL.md` | - | S2: one unreadable sample marks the whole dataset failed in the app; read `convert/1` per file |
| APP-ENGINE-LOCK | `docs/coda/prompt/APP-ENGINE-LOCK.md` | - | S3: whole-sample conversion, mzML validation and copies run under the app's engine lock or on its main thread |
| GZ-STREAM-NATIVE | `docs/coda/prompt/GZ-STREAM-NATIVE.md` | - | S3: a `.mzML.gz` is held whole in RAM by app and CLI (2x RSS, refused above 1 GiB); the site streams it |
| WIFF-ONE-SAMPLE-OPEN | `docs/coda/prompt/WIFF-ONE-SAMPLE-OPEN.md` | - | S3: native one-sample routes decode every sample of a `.wiff` (6x on 24 samples) |
| CONVERT-DATASET-HASH | `docs/coda/prompt/CONVERT-DATASET-HASH.md` | - | S3: `file convert` re-reads a multi-sample dataset per sample (72x its bytes on 32 samples, 3x the time) |
| LLM-FACTS-STREAM | `docs/coda/prompt/LLM-FACTS-STREAM.md` | - | S3: `llm inspect` and `llm params` hold 4.4x the mzML in RAM (2.6 GB for 595 MB) |
| FLOW-MZML-BLOCK-READ | `docs/coda/prompt/FLOW-MZML-BLOCK-READ.md` | - | S3 (read): site Flow steps copy a whole mzML about five times before the memory estimate; measure first |
| THERMO-PARENT-LOOKUP | `docs/coda/prompt/THERMO-PARENT-LOOKUP.md` | - | S3 (read): Thermo parent-scan lookup is quadratic on SRM-only or PRM-only runs; measure first |
| ADAP-RESOLVE-DENSE | `docs/coda/prompt/ADAP-RESOLVE-DENSE.md` | - | AUDIT-A S3: `features.detect` `adap_localmin` 47.6 s per file against 0.9 s (50,000 scans): a run-long copy and sort per chromatogram |
| MS2-FEATURE-LOOKUP | `docs/coda/prompt/MS2-FEATURE-LOOKUP.md` | - | AUDIT-A S3: `spectra.ms2` with a feature table: 199.6 s against 6.35 s (100,000 scans x 50,000 rows) |
| ISO-GROUPER-QUADRATIC | `docs/coda/prompt/ISO-GROUPER-QUADRATIC.md` | - | AUDIT-A S3: `isotopes: grouper` scans all features per step: 8.0 s against 1.0 s at 20,000 features |
| ALIGNED-OPS-SCALE | `docs/coda/prompt/ALIGNED-OPS-SCALE.md` | - | AUDIT-A S3: weak-tier append 30.6 s at 100,000 rows; `sort_rows` holds two tables (+403 MB at 100,000 x 200) |
| EXPORT-SHEET-MEMORY | `docs/coda/prompt/EXPORT-SHEET-MEMORY.md` | - | AUDIT-A S3: `csv_semicolon`/xlsx sheet peaks at +1,984 MB for 261 MB of text (100,000 x 200); one `String` per cell in every text export |
| WASM-BYTES-GUARD | `docs/coda/prompt/WASM-BYTES-GUARD.md` | - | S4: the guard on whole-buffer wasm exports misses `LinkEvidence::table`, `Option`, `String`; stale `flowtab` measurement |
| CATALOG-PATH-FLAGS | `docs/coda/prompt/CATALOG-PATH-FLAGS.md` | - | S4: `commands --json PATH` omits accepted flags for 54 of 115 commands (`flow run --dry-run`, `--workers`) |
| CONVERT-FOLDER-MZML | `docs/coda/prompt/CONVERT-FOLDER-MZML.md` | - | S4: a plain mzML in an input folder fails `file convert` after two reads; the dry run says otherwise |
| MASSCAL-CLI | `docs/coda/prompt/MASSCAL-CLI.md` | - | S4: parity, the background mass check has no CLI route (the catalog has 12 B of room: find room first) |
| ION-TABLE-SUMS | `docs/coda/prompt/ION-TABLE-SUMS.md` | - | the `--sums` row of `peak table --ions`: its ion cells (empty today) as the sum of the ions of the rows that share a factor |
| ION-COUNTS-LABELS | `docs/coda/prompt/ION-COUNTS-LABELS.md` | needs owner decision: real-file facts (counts and format only, never names or data) | read the fill time of a trap scan and the Q1 scan time, step and range of `raw xic --ions` from `method/1`, once their labels are known |
| TP-GENERATE-M2-OBSERVED | `docs/coda/prompt/TP-GENERATE-M2-OBSERVED.md` | - | feed the observed parent M+2/M of `raw isotopes` to the `m2_ref` of the `tp.generate` formula filter, logged, instead of a typed number |
| KINETICS-VIEW | `docs/coda/prompt/KINETICS-VIEW.md` | - | the decay plot of `quant.kinetics`: points, fit and k interval per ion and series, the UV factor per file, the flagged points |
| KINETICS-FORMATION | `docs/coda/prompt/KINETICS-FORMATION.md` | - | opt-in formation-decay fit of a product in `quant.kinetics` (`fit_consecutive`, k1 of the parent as input), logged |
| FLOW-TABLE-FINAL | `docs/coda/prompt/FLOW-TABLE-FINAL.md` | - | mzflow 2b: mark one feature table of the Flow list as the final one; the choice is kept and logged |
| PARENT-INCHI-TEXT | `docs/coda/prompt/PARENT-INCHI-TEXT.md` | - | a pasted InChI string as the parent: parse it to a structure in Rust (today only an InChIKey lookup works; `err.mol.draw.inchi`) |
| PARENT-MOLFILE-FILE | `docs/coda/prompt/PARENT-MOLFILE-FILE.md` | - | a `.mol`/`.sdf` file picker on the Flow parent card (the card reads a molfile only from the CLI today) |
| PARENT-MS2-SCAN | `docs/coda/prompt/PARENT-MS2-SCAN.md` | - | the reference MS2 of the parent card: check the scan exists in the file and show it |
| FEATURE-KINETICS | `docs/coda/prompt/FEATURE-KINETICS.md` | - | mzflow 6: the kinetics slot, `kin-series/1`, `table kinetics` |
| KINETIC-CLASS-TABLE | `docs/coda/prompt/KINETIC-CLASS-TABLE.md` | - | `table.kinetic_class` also writes the class and ratios as columns of a `.mzfeat` (opt-in port) so the table view can filter and sort by class |
| KINETIC-CLASS-ENTRY | `docs/coda/prompt/KINETIC-CLASS-ENTRY.md` | KINETIC-CLASS-TABLE | the entry of the kinetic class table in the list of feature tables shows the class counts (the card already does) |
| FEATURE-UV | `docs/coda/prompt/FEATURE-UV.md` | - | mzflow 8: the UV-Vis slot, `table uv` |
| MS2-LINK-FILES | `docs/coda/prompt/MS2-LINK-FILES.md` | - | mzflow 9: an executor for `features.ms2_link`, dedicated MS2 files, manual link and unlink |
| LINK-PILLARS | `docs/coda/prompt/LINK-PILLARS.md` | - | mzflow 10: step `tp.pillars`, the three pillars of the parent-TP link |
| FEATURE-CARD-EXPORT | `docs/coda/prompt/FEATURE-CARD-EXPORT.md` | - | mzflow 11: `table card`, one HTML page per feature with SVG charts and provenance |
| SLOTS-SOURCE-STEP | `docs/coda/prompt/SLOTS-SOURCE-STEP.md` | - | `feature-slots/1` names the exact step and output of each slot, not the step by kind; the page passes the table name |
| INSTRUMENT-PRESETS | `docs/coda/prompt/INSTRUMENT-PRESETS.md` | - | mzflow 12: detection presets named after the instrument (+-0.5 Da, +-5 ppm) |
| POLPAIR-CLI | `docs/coda/prompt/POLPAIR-CLI.md` | - | mzflow 13: CLI and app route for the wasm `cross_polarity` (`polpair/1`) |
| AUDIT-ACTOR | `docs/coda/prompt/AUDIT-ACTOR.md` | - | mzflow 14: `actor` user / auto / agent in the logs; an agent never overwrites a user decision |
| TP-SUSPECT-POLARITY | `docs/coda/prompt/TP-SUSPECT-POLARITY.md` | - | mzflow 15d: the polarity of a `tp.suspects` row reaches the union table (today only the table recipe holds it) |
| TP-TEMPLATE-PILLARS | `docs/coda/prompt/TP-TEMPLATE-PILLARS.md` | LINK-PILLARS | mzflow 15c: the TP study template swaps `table.compare` for `table.kinetic_class` and ends with `tp.pillars` |
| AI-FEATURE-PROPOSAL | `docs/coda/prompt/AI-FEATURE-PROPOSAL.md` | FEATURE-CARD-EXPORT, AUDIT-ACTOR | mzflow 16: the assistant proposes 1-3 structures from one feature's text card |
| TP-LINK-GENERATIONS | `docs/coda/prompt/TP-LINK-GENERATIONS.md` | - | `tp.link` and `tp.filter` accept the `hypotheses/3` of a `tp.generate` run with 3 generations, a cap or a user rule file (today `err.flow.link.hypotheses`) |
| BIOTRANSFORMER-PROOFS | `docs/coda/prompt/BIOTRANSFORMER-PROOFS.md` | - | mzflow 19 follow-up: `tp.link` and `tp.filter` keep the imported hypotheses of `tp.generate` (today a registry with imported entries is refused there) |
| BIOTRANSFORMER-SITE | `docs/coda/prompt/BIOTRANSFORMER-SITE.md` | - | mzflow 19 follow-up: the site and the app write the BioTransformer input from the parent card and take its output on the Flow `imported` input |
| BIOTRANSFORMER-FORMAT | `docs/coda/prompt/BIOTRANSFORMER-FORMAT.md` | needs owner decision: the header line of one real BioTransformer output CSV (column names only, no data) | mzflow 19 follow-up: check the column aliases of the reader against a real output |
| ECOSAR-IO | `docs/coda/prompt/ECOSAR-IO.md` | - | mzflow 20 (v2): ECOSAR by file exchange |
| RAW-VERSIONS | `docs/coda/prompt/RAW-VERSIONS.md` | needs owner decision: the version numbers of the owner's Thermo `.raw` files (format facts only) | mzflow 21: Thermo `.raw` versions beyond 57, 63, 64, 66 |
| STATES-REST | `docs/coda/prompt/STATES-REST.md` | - | AU-3: `states` for `table.pca` and `table.compare`; `below_loq` has no source in `table.stats` or `quant.curve` today |
| NA-CELL-STATE | `docs/coda/prompt/NA-CELL-STATE.md` | - | AU-3: aligned CSV `na` versus `absent`, Dig points; decided 26 Nov: opt-in step parameter prints `NA`, default bytes unchanged; per-cell S/N not decided |
| SHAPE-GATES-OTHER | `docs/coda/prompt/SHAPE-GATES-OTHER.md` | - | the `quant targets` peak-shape gates (`min_half`, `max_fwhm`, `max_asym`) and the six-check decision log in `peak auto-lr`, `peak table --auto`, `chrom.transitions`, Dig and `raw xic` |
| MZTAB-CELL-STATE | `docs/coda/prompt/MZTAB-CELL-STATE.md` | - | AU-3: per-cell value state in `export.mztab` (areas only today); decided 26 Nov: opt-in parameter, default bytes unchanged |
| BLANK-BAND | `docs/coda/prompt/BLANK-BAND.md` | - | AU-6: blank level per m/z band in `estimate`; `rotte` must not grow |
| RT-DRIFT-OPTIONS | `docs/coda/prompt/RT-DRIFT-OPTIONS.md` | - | AU-6: `moved` and `search` of the `estimate` drift as options of the command (today only in the request body); the catalog has about 12 B of room |
| RT-DRIFT-CURVE | `docs/coda/prompt/RT-DRIFT-CURVE.md` | - | AU-6: `estimate` names `loess` or `ransac` instead of `piecewise` when the measured shifts are not a steady offset |
| LLM-PARAMS-PAGE | `docs/coda/prompt/LLM-PARAMS-PAGE.md` | - | AU-6: the assistant page measures `estimate/1` of the open files and passes it to `params.propose` (the wasm export already takes it) |
| MIN-POINTS-CYCLE | `docs/coda/prompt/MIN-POINTS-CYCLE.md` | needs owner decision: a new `cycle` member of `estimates/1` changes the bytes of the `features.estimate` output | AU-6: `estimate` proposes `features.detect.min_points` from the FWHM and the MS1 cycle time |
| UNION-DATAFILE | `docs/coda/prompt/UNION-DATAFILE.md` | - | AU-4: `features.union` reads aligned tables with `datafile:` states, the accepted states logged |
| UNION-POLARITY-NODE | `docs/coda/prompt/UNION-POLARITY-NODE.md` | - | AU-4: page node of `features.union` with a polarity split |
| UNION-WEB-TESTS | `docs/coda/prompt/UNION-WEB-TESTS.md` | - | AU-4: cache-hit path of flow-web-companions, real `lr_union` answer shape, module sizes |
| BLANK-SUMMARY | `docs/coda/prompt/BLANK-SUMMARY.md` | - | AU-7: CLI summary line of the blank filter |
| BLANK-FOLD-COLUMN | `docs/coda/prompt/BLANK-FOLD-COLUMN.md` | - | AU-7: `blank_fold` as an opt-in per-row export column |
| BLANK-CONTAM-TARGETS | `docs/coda/prompt/BLANK-CONTAM-TARGETS.md` | - | the contaminant flag of `export.inclusion` on the target lists of `quant targets` and `quant union` |
| ITEMS-BACKGROUND-SAMPLE | `docs/coda/prompt/ITEMS-BACKGROUND-SAMPLE.md` | - | follow-up of FIRST-SAMPLE-HINTS: `file items` and `trace background` take `--sample ID` like `dad`, so their hint names the flag and not `file convert` |
| RT-REF-OTHER-STEPS | `docs/coda/prompt/RT-REF-OTHER-STEPS.md` | - | an internal-reference RT mode (`rt_ref` of `quant.targets`) for `peak`, `trace xic` and the `features` alignment; reuse `quant_targets::rtref` |
| MZ-OFFSET-POLARITY | `docs/coda/prompt/MZ-OFFSET-POLARITY.md` | - | per-polarity `--mz-offset` spec (`+:AUTO,-:AUTO`) for `trace xic` and `features`, as `quant targets --offset auto` already does per file and polarity |
| DAD-DELAY-APPLY | `docs/coda/prompt/DAD-DELAY-APPLY.md` | - | opt-in PDA/UV detector delay applied at conversion from the `dad delay` estimate; `file convert` hints the command when UV and MS traces disagree |
| ROLE-WORDS-CLI | `docs/coda/prompt/ROLE-WORDS-CLI.md` | - | `sample table --role dark=dc,dk` word list and the `model` op as a site op in a lazy module (`rotte` and `hr` are full) |
| SAMPLE-PAIR-SITE | `docs/coda/prompt/SAMPLE-PAIR-SITE.md` | - | `sample pair` as a site op: the pairing notes before the run, same bytes as the CLI route |
| TP-LINK-NOTES | `docs/coda/prompt/TP-LINK-NOTES.md` | - | `tp.link` pairing notes in a result document (its output is a binary `.mzfeat`; no byte may change) |
| ROLE-SHORT-NAMES | `docs/coda/prompt/ROLE-SHORT-NAMES.md` | - | short ambiguous names (`dk`, `dc`, a lone `D`) reported as possible roles, never guessed |
| RAWXIC-PARITY | `docs/coda/prompt/RAWXIC-PARITY.md` | - | AU-13: equality with `trace xic` + `peak auto-lr` and `quant targets` on the wasm leg; app-leg `--sample` if the limit is not real |
| RAW-COMPANIONS | `docs/coda/prompt/RAW-COMPANIONS.md` | - | AU-16: `raw companions` (study §5); new lazy module |
| RAW-PROFILE | `docs/coda/prompt/RAW-PROFILE.md` | - | AU-17: `raw profile` (study §6); new lazy module |
| RAW-MS2 | `docs/coda/prompt/RAW-MS2.md` | - | AU-15: `raw ms2` list, spectrum, xic (study §8); new lazy module |
| SUM-CHANNEL | `docs/coda/prompt/SUM-CHANNEL.md` | - | `spectrum get --sum --id`: a channel's scans in the sum evidence without growing `rawxic` over 5 % |
| FILE-METHOD-FIELDS | `docs/coda/prompt/FILE-METHOD-FIELDS.md` | needs owner decision: counts and format facts of the real `.wiff` method streams (which field holds fill time and Q1 resolution, how many samples and experiments carry them), never file names or data | `file method`: decode fill time and Q1 resolution of `.wiff`; then write MS:1000927 in the mzML |
| MS2-PEAK-HR-NOISE | `docs/coda/prompt/MS2-PEAK-HR-NOISE.md` | - | `spectrum get --peak auto` at a high-resolution level keeps every unmatched noise line above zero (about 1,600 lines on a synthetic Orbitrap parent peak); a net-intensity floor as a `--set` parameter with its default printed |
| CLICK-HR-GUARD | `docs/coda/prompt/CLICK-HR-GUARD.md` | - | the click on a high-resolution trace gets the same refusal guard and evidence as the low-resolution click, and the guard S/N matches the S/N of the table |
| CLICK-LABEL-HOVER | `docs/coda/prompt/CLICK-LABEL-HOVER.md` | needs owner decision: whether overlaid panels label only the selected or hovered integration | hover shows the area label of an integration on crowded overlaid traces (owner decides: selected-only labels), and a keyboard action integrates all channels at the cursor time |
| PANEL-DRAG-SCROLL | `docs/coda/prompt/PANEL-DRAG-SCROLL.md` | - | the page scrolls near the window edge while a panel handle is dragged, so a panel can be dropped past the visible part of a long stack |
| APP-SIGN-NOTARISE | `docs/coda/prompt/APP-SIGN-NOTARISE.md` | needs owner decision: Apple Developer account and notarisation credentials, Windows signing service | sign and notarise the Mac app (and sign the Windows installer) of `app-prebuilt` in the same build |
| APP-ROLLING-NOTICE | `docs/coda/prompt/APP-ROLLING-NOTICE.md` | - | an installed app says when `app-prebuilt` holds a newer commit than the running binary (opt-in, once a day, silent on error) |
| BROWSER-NOTICE-REAL | `docs/coda/prompt/BROWSER-NOTICE-REAL.md` | needs owner decision: a real Safari test needs Federico's Mac (and a Firefox install) | try the closable browser notice in real Safari and Firefox, not only Chromium with `?cap-off=` |
| MENU-LABELS-LEFTOVERS | `docs/coda/prompt/MENU-LABELS-LEFTOVERS.md` | - | short wording (no articles) for aria names of menu entries, dialog and side-panel button labels, and help text that quotes an old entry name |
| TIP-SINGLE-FILE-LEGEND | `docs/coda/prompt/TIP-SINGLE-FILE-LEGEND.md` | needs owner decision: whether a single-file session drops the file name from the legends and other readouts too | the chromatogram hover box drops the file name with one file loaded; the legend chips, the XIC lens and the peak label box still repeat it |
| UI-MORE-REMOVE | `docs/coda/prompt/UI-MORE-REMOVE.md` | - | remove the app-bar "More" menu; Search lists what is not in the bar |
| UI-XIC-ONE-ENTRY | `docs/coda/prompt/UI-XIC-ONE-ENTRY.md` | needs owner decision: X1 (panel bar owns XIC) or X2 (top row keeps it) | one XIC entry; hint, tour and Search follow |
| UI-HIDE-IDLE | `docs/coda/prompt/UI-HIDE-IDLE.md` | - | hide bar and header controls that can do nothing with one file |
| UI-NAMES | `docs/coda/prompt/UI-NAMES.md` | - | one name per thing in bars and headers |
| AUDIT-UI-MENUS-LATER | `docs/coda/prompt/AUDIT-UI-MENUS-LATER.md` | needs owner decision: which parked item, one at a time | packages 5-12 of `docs/studies/UI_MENUS_STUDY.md` |
| POLARITY-PAIR-RTMAP | `docs/coda/prompt/POLARITY-PAIR-RTMAP.md` | - | optional RT map between the two polarity methods in `features.pair` (two gradients), logged like `rt_warp` of `features.union` |
| NIGHT-WINDOWS-PYTEST | `docs/coda/prompt/NIGHT-WINDOWS-PYTEST.md` | - | six pytest tests red on the Windows runner of the nightly (`test_cli_prebuilt` x3, `test_controlla_coda`, `test_parita_pack`, `test_parent_wasm`), also red on main: fix the cause, same assertions |
| NIGHT-FF-WEBKIT-E2E | `docs/coda/prompt/NIGHT-FF-WEBKIT-E2E.md` | - | nightly Firefox `e2e_a11y_dati` (snap button contrast in forced colours) and WebKit `e2e_safari_ipad` (tap outside finds no empty point), also red on main |
| WIFF-OPEN-PUT | `docs/coda/prompt/WIFF-OPEN-PUT.md` | - | Open selected on 4 ticked samples still takes about 300 ms in `e2e_wiff_choose.py` after the index is open ahead: `lr_put` re-checks each copy in place and writes the stub (about 80 ms per sample), then `lr_method_warnings` and `lr_entry` run; make that near zero too |
| CATALOGUE-METALS | `docs/coda/prompt/CATALOGUE-METALS.md` | - | metal dithiocarbamate fungicides (ziram, propineb, maneb, zineb, mancozeb) are not in the built-in list: the formula engine has no Zn or Mn mass, so a record with them is `badFormula` |
| CATALOGUE-FOSETYL | `docs/coda/prompt/CATALOGUE-FOSETYL.md` | - | fosetyl and fosetyl-aluminium are not in the built-in list: PubChem has no fosetyl anion (its "Fosetyl" is a protonated cation, the aluminium salt a multi-component record); choose the source of the anion `[M]-` |
| PHONE-TRACES-SITE | `docs/coda/prompt/PHONE-TRACES-SITE.md` | - | the page writes the `.mztraces` of a table beside it in OPFS (the wasm route `table_row_traces_set` exists, no page plumbing or button yet), so a phone gets charts without the CLI |
| TRACES-SET-DRYRUN | `docs/coda/prompt/TRACES-SET-DRYRUN.md` | - | `table row --id LIST or all --traces --dry-run`: the ids, the files and the size of the `.mztraces`, once the compact catalog has bytes to spare |
| E2E-IMPAGINAZIONE-FLAKE | `docs/coda/prompt/E2E-IMPAGINAZIONE-FLAKE.md` | - | `e2e_impaginazione` fails now and then in CI (nightly runs 46416976116 and 46252765048, PR run 46480415987) and passes in others: make the failure visible, reproduce it, fix the cause |
| CLI-OTHER-OUT-FLAGS | `docs/coda/prompt/CLI-OTHER-OUT-FLAGS.md` | - | the output flags other than `--out` (`--report`, `--notes`, `--emit-set`, `--full`) can still overwrite an input |
| APP-FILES-JSON-DAMAGED | `docs/coda/prompt/APP-FILES-JSON-DAMAGED.md` | - | S1: `files.json` of the app is read as empty when unparsable and the next save replaces it; list, remove and the resets drop their write errors |
| APP-STORE-NOTICE-SHOWN | `docs/coda/prompt/APP-STORE-NOTICE-SHOWN.md` | - | S2: the page swallows the error of `lr_kv_get` at start, so a damaged `kv.json` set aside by the app is never shown to the user |
