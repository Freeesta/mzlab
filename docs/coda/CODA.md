# Roadmap queue (CODA)

The queue of ready-to-run roadmap tasks: every row has a ready prompt file. This file holds the FREE rows (`needs first` is `-`); rows waiting on an owner decision, the owner's Mac or another row live in `docs/coda/CODA-2.md` (own 25,600 B cap, same columns, ids unique across both). When a row becomes free, move it here.

## Pilot assignments

Check the [pilot milestone](https://github.com/Freeesta/mzlab/milestone/1) by exact task ID before dispatch. A matching issue tracks the same work. Use its owner and group order. An issue without a confirmed assignment does not reserve files. Add one GitHub closing line per completed issue in the delivery PR and list the same IDs under Queue. Leave incomplete work open.

## How it works
1. One row is one task. Rows are grouped in packages: the letter at the start of the notes. A package is one area with its own files, so one chat takes the rows of one package in table order and chats on different packages do not touch the same files. Packages: A readers and mzML · B site reads vendor files directly · C fast `.raw` opening · D isotopes · E search box and text reader · F Flow steps and tables (engine) · G map, feature table, integration (UI) · H spectrum tools · I desktop app · J app in real windows and installers · K CI, night, security, privacy · L site interface · M docs, community, paper · Z alone, last. Inside a package, rows are in launch order. CODA-2.md uses the same letters.
2. A row is launched by opening a chat whose prompt is `Read docs/coda/prompt/<ID>.md and do it`, with the coordinator's authority note.
3. A row whose chat or PR is open is skipped. A task already implemented on main is a discoverability row (`FIND-*`), never dropped: find why the feature was not reached and fix that. The coordinator checks open chats and PRs; this file holds no running state.
4. At most the owner's global chat cap of worker chats is open at once, one interface chat at a time; the model is the project default unless the coordinator names one.
5. A row whose `needs first` names ids is launched only after those rows are gone (merged); `chat:<ID>` is a chat started with an inline prompt, with no row; `-` means it can start now.
6. A row with `needs owner decision: <what>` is not launched by the coordinator; the owner answers first. It also marks work that must run on the owner's Mac. Owner's rule (9 Dec 2026): a row that improves or aligns saved results, even with new bytes, needs no decision; only real product choices do.
7. A task PR does not touch this file or `docs/coda/prompt/`: its body has a `## Queue` section with the rows to remove (its own, its id in other rows' `needs first`) and the rows to add, one per concrete follow-up with its prompt text. After the merges, the queue is updated by a docs-only PR.
8. A study, audit or bug hunt is different: its own chat writes its rows here and their full prompts (files, measures, choices, done criterion) in its PR or in a docs-only queue PR right after, while it has the context. Never only in a PR body, a project file or a chat.
9. If the task turns out blocked or obsolete, the PR body says so and still lists the row to remove.
10. Every prompt starts with `Read docs/coda/BRIEF.md.` and is at most 3,500 B; ids are upper case words joined by hyphens, at most 24 characters.
11. `python3 tools/controlla_coda.py` checks all of this.

## Queue
| id | prompt file | needs first | notes |
|---|---|---|---|
| WIFF-EPI-TIC | `docs/coda/prompt/WIFF-EPI-TIC.md` | - | A · 3200 QTRAP EPI file: msconvert writes a TIC chromatogram, mzLab does not (found by the rtmsEcho cross-check) |
| THERMO-MZML-REST | `docs/coda/prompt/THERMO-MZML-REST.md` | - | A · Thermo mzML: resolving power, PDA, precursor intensity, LTQ FT; filter: Stellar decimals, GC TSQ 9000, lock |
| AGILENT-QQQ-READ | `docs/coda/prompt/AGILENT-QQQ-READ.md` | - | A · Agilent QqQ full-scan/product-ion as spectra; format 2/3 blocks of other sizes (PIscan, NL, MS2 SIM) |
| SLD-READ-CORE | `docs/coda/prompt/SLD-READ-CORE.md` | - | A · Thermo study: read the Xcalibur sequence `.sld` into a `sequence/1` document |
| METH-OPEN-FILE | `docs/coda/prompt/METH-OPEN-FILE.md` | - | A · Thermo study: open a standalone `.meth` through the `.raw` method decoder |
| WIFF-READ-FAST | `docs/coda/prompt/WIFF-READ-FAST.md` | - | A · SCIEX audit 10 Dec: .wiff.scan decoding, light site probe, OLE2 sector runs, one time vector for scheduled MRM |
| MZML-OFFICIAL-SAMPLES | `docs/coda/prompt/MZML-OFFICIAL-SAMPLES.md` | - | A · PSI sample files (tiny1 in 4 formats, small.pwiz, small_zlib, small_miape, PDA) as tests |
| MZML-OUT-VALIDATE | `docs/coda/prompt/MZML-OUT-VALIDATE.md` | - | A · our mzML vs xsd 1.1.1 + idx 1.1.3, mapping file, OpenMS and Java validators |
| MZML-DAMAGED-SPECTRA | `docs/coda/prompt/MZML-DAMAGED-SPECTRA.md` | - | A · owner rule: NaN points, broken arrays in one spectrum open with a count, not a refusal |
| MZML-ZSTD | `docs/coda/prompt/MZML-ZSTD.md` | - | A · zstd array compression terms MS:1003780-82 (OpenMS 3.5, MSConvert) |
| MZML-IM-DIA | `docs/coda/prompt/MZML-IM-DIA.md` | - | A · PSI IM-MS and DIA best practices rc 2026: read and write |
| MZML-DRAFT-XML | `docs/coda/prompt/MZML-DRAFT-XML.md` | - | A · mzML named .xml (0.93 drafts) recognised by content |
| MZML-WRAPPED | `docs/coda/prompt/MZML-WRAPPED.md` | - | A · .mzML.bz2, one-file .mzML.zip, .gz.gz opened directly |
| MZDATA-READ | `docs/coda/prompt/MZDATA-READ.md` | - | A · read mzData 1.05 |
| MZMLB-READ | `docs/coda/prompt/MZMLB-READ.md` | - | A · read mzMLb (HDF5) |
| MZML-CORPUS-SWEEP | `docs/coda/prompt/MZML-CORPUS-SWEEP.md` | - | A · tool: public mzML corpus vs pyteomics, generated table |
| MZML-STANDARD-AUDIT | `docs/coda/prompt/MZML-STANDARD-AUDIT.md` | - | A · study: every element of mzML 1.1 read, kept or dropped |
| EXT-ROW-EXTRA | `docs/coda/prompt/EXT-ROW-EXTRA.md` | - | B · site `.raw` index asks the module for light extras only |
| RAW-SIDECAR-INDEX | `docs/coda/prompt/RAW-SIDECAR-INDEX.md` | - | B · engine audit 2.2: lazy raw modules reopen the .mzidx on every request, measure then keep it open |
| APP-ENGINE-WASM-GAP | `docs/coda/prompt/APP-ENGINE-WASM-GAP.md` | - | B · engine audit 3.1: peak labels, peak quality and background in an offline app need the site's engine module, which the binary lacks |
| INDEX-RANGES-PARALLEL | `docs/coda/prompt/INDEX-RANGES-PARALLEL.md` | - | C · Thermo open study: index of one large file built on every core over ranges of scans, same bytes |
| RAW-TRAILER-ONCE | `docs/coda/prompt/RAW-TRAILER-ONCE.md` | - | C · Thermo open study: Thermo scan table: read of the scan trailer, the rest of the table time after PR 4515 |
| APP-OPEN-ENTRY | `docs/coda/prompt/APP-OPEN-ENTRY.md` | - | C · Thermo open study: app: `lr_entry` takes 1.3 s on a large vendor sample after its index is built |
| RAW-FIRST-CLICK-WARM | `docs/coda/prompt/RAW-FIRST-CLICK-WARM.md` | - | C · site: a click on the provisional TIC of a .raw answers from a reader kept warm (0.6 s to under 0.1 s) (PR 4682) |
| RAW-OPEN-PREVIEW-APP | `docs/coda/prompt/RAW-OPEN-PREVIEW-APP.md` | - | C · app: early TIC of a `.raw` from the scan head |
| XIC-BEFORE-INDEX-ASK | `docs/coda/prompt/XIC-BEFORE-INDEX-ASK.md` | - | C · several ions and formulas in the XIC before the index |
| RAW-SCAN-EARLY-CLI | `docs/coda/prompt/RAW-SCAN-EARLY-CLI.md` | - | C · CLI route for the early scan of a vendor file (`early_scan/1`) (PR 4682) |
| ISO-FIT-MORE | `docs/coda/prompt/ISO-FIT-MORE.md` | - | D · flag saturated sticks; fit element counts and charge |
| ISO-OVERLAY-MORE | `docs/coda/prompt/ISO-OVERLAY-MORE.md` | - | D · profile line at unit resolution, palette 'Isotope simulation', periodic table to the pattern on the spectrum (UI) |
| SEARCH-NAMES-ROUTE | `docs/coda/prompt/SEARCH-NAMES-ROUTE.md` | - | E · formula-dialog names and search box read through one route |
| FORMULA-GRAMMAR | `docs/coda/prompt/FORMULA-GRAMMAR.md` | - | E · hydrates, isotopes, [2M+Na]+, [M+2H]2+ |
| TEXT-READ-CLI | `docs/coda/prompt/TEXT-READ-CLI.md` | - | E · `ion read`: CLI route of the text reader |
| JS-MASS-CLEANUP | `docs/coda/prompt/JS-MASS-CLEANUP.md` | - | E · no mass sums in JS |
| SEARCH-ION-ANSWERS | `docs/coda/prompt/SEARCH-ION-ANSWERS.md` | - | E · search study: `caffeine M+Na`, SMILES, `frag C7H7+`/`nl CO2`, typed m/z in the open spectrum |
| SEARCH-CALC-ANSWERS | `docs/coda/prompt/SEARCH-CALC-ANSWERS.md` | - | E · search study: two masses to Δ Da/ppm/resolving power, unit conversion, CF2/CH2 series and KMD |
| SEARCH-JUMP-ANSWERS | `docs/coda/prompt/SEARCH-JUMP-ANSWERS.md` | - | E · search study: `scan 1234`, files, settings, help notes and tour, commands with arguments (UI) |
| PQN-NORM | `docs/coda/prompt/PQN-NORM.md` | - | F · FLOW_GAPS: PQN normalisation |
| BASELINE-ARPLS | `docs/coda/prompt/BASELINE-ARPLS.md` | - | F · arPLS baseline |
| NORM-ISTD-MORE | `docs/coda/prompt/NORM-ISTD-MORE.md` | - | F · after PR 4289 (istd_nearest, istd_propose): one standard per RT window; `table istd` (check main first) |
| NA-CELL-SNR | `docs/coda/prompt/NA-CELL-SNR.md` | - | F · AU-3: per-cell S/N in the aligned CSV and the `.mzfeat` store |
| HAZARD-EXECUTOR | `docs/coda/prompt/HAZARD-EXECUTOR.md` | - | F · FLOW_GAPS: `annot.hazard` executor |
| FBMN-BUNDLE | `docs/coda/prompt/FBMN-BUNDLE.md` | - | F · FLOW_GAPS: GNPS FBMN export bundle |
| LIBSET-TABLE-MATCH | `docs/coda/prompt/LIBSET-TABLE-MATCH.md` | - | F · several libraries at once, duplicates grouped |
| FILE-RESPONSE-EVIDENCE | `docs/coda/prompt/FILE-RESPONSE-EVIDENCE.md` | - | F · per-file response factor as evidence |
| RUN-REPORT-FILES-SCHEMA | `docs/coda/prompt/RUN-REPORT-FILES-SCHEMA.md` | - | F · `files` of `run-report/2` and `flowrun/1` names the partial-read and side-lobe notes (PR 4660) |
| RT-WARP-REPORT | `docs/coda/prompt/RT-WARP-REPORT.md` | - | F · the RT correction says what it did |
| KINCLASS-TEST-TIMES | `docs/coda/prompt/KINCLASS-TEST-TIMES.md` | - | F · kinetic-class tests give the treated file a time |
| SEMIQUANT-STUDY | `docs/coda/prompt/SEMIQUANT-STUDY.md` | - | F · Gemini idea 4 (owner yes 9 Dec, after 1-3): standard-free semi-quantification, study |
| MAP-CASCADE | `docs/coda/prompt/MAP-CASCADE.md` | - | G · chromatogram cascade view of the map, an extra view (UI) |
| TABLE-DIFF-RUNS | `docs/coda/prompt/TABLE-DIFF-RUNS.md` | - | G · cross-field ideas 2b: rows gained, lost, split, merged between two feature tables (owner yes 10 Dec) |
| SEQ-CARRYOVER | `docs/coda/prompt/SEQ-CARRYOVER.md` | - | G · cross-field ideas 3a: carry-over percent in the blanks after a loaded sample (owner yes 10 Dec) |
| MAP-TREND-MARKERS | `docs/coda/prompt/MAP-TREND-MARKERS.md` | - | G · map markers by trend against time 0 (UI) |
| MARKS-TO-ROWS | `docs/coda/prompt/MARKS-TO-ROWS.md` | - | G · hand-marked map points become rows (UI) |
| MANINT-FOLLOW-SHAPE | `docs/coda/prompt/MANINT-FOLLOW-SHAPE.md` | - | G · cross-field ideas 1a: shape similarity of a followed manual window (owner yes 10 Dec) |
| PARAM-OPTIMIZE-SITE | `docs/coda/prompt/PARAM-OPTIMIZE-SITE.md` | - | G · «Try variants» in the estimate panel |
| ION-RATIO-SITE | `docs/coda/prompt/ION-RATIO-SITE.md` | - | G · owner 8 Dec: show the EU ion-ratio check in the interface |
| BP4NTA-PAGE | `docs/coda/prompt/BP4NTA-PAGE.md` | - | G · BP4NTA sheet and PFAS levels in the site and app |
| SPEC-CHARGE-DECONV | `docs/coda/prompt/SPEC-CHARGE-DECONV.md` | - | H · Xcalibur study: one HR spectrum to isotope clusters with charge and neutral mass |
| MS2-RESIDUAL | `docs/coda/prompt/MS2-RESIDUAL.md` | - | H · cross-field ideas 4b: MS2 remainder after a reference spectrum is subtracted (owner yes 10 Dec) |
| DAD-PEAK-PURITY | `docs/coda/prompt/DAD-PEAK-PURITY.md` | - | H · Xcalibur study: UV peak purity across a DAD peak, numbers shown |
| QUAN-CURVE-VIEW | `docs/coda/prompt/QUAN-CURVE-VIEW.md` | - | H · Xcalibur study: Quan-like calibration view in the site (owner yes 9 Dec, Flow stays hidden) |
| VIEW-LAYOUT-FILE | `docs/coda/prompt/VIEW-LAYOUT-FILE.md` | - | H · Xcalibur study: save a panel layout and apply it to other files; CLI layout render |
| RAW-MS2-FIND-FILES | `docs/coda/prompt/RAW-MS2-FIND-FILES.md` | - | H · `raw ms2 find` over many files in one call |
| APP-QUIT-RESULTS | `docs/coda/prompt/APP-QUIT-RESULTS.md` | - | I · app close: ask Save / Do not save / Cancel for results and tables not exported (one shared dirty registry, Draw first) |
| APP-RESUME-SESSION | `docs/coda/prompt/APP-RESUME-SESSION.md` | - | I · owner 9 Dec: a «Reopen last session» button on the start page (app still starts empty) |
| APP-SAVE-FEEDBACK | `docs/coda/prompt/APP-SAVE-FEEDBACK.md` | - | I · every export says where it went, Show in folder |
| APP-BUSY-AWAKE | `docs/coda/prompt/APP-BUSY-AWAKE.md` | - | I · no throttling or idle sleep while a job runs |
| APP-JOB-DONE-SIGNAL | `docs/coda/prompt/APP-JOB-DONE-SIGNAL.md` | - | I · progress on the Dock / taskbar icon, one sign when a job ends |
| APP-WIN-CAPTION-NATIVE | `docs/coda/prompt/APP-WIN-CAPTION-NATIVE.md` | - | I · Windows header with Snap Layouts, system menu, inactive look |
| APP-A11Y-OS-FOLLOW | `docs/coda/prompt/APP-A11Y-OS-FOLLOW.md` | - | I · app follows OS contrast, motion, text scale; window buttons by keyboard |
| APP-QUIT-CRASH-GUARD | `docs/coda/prompt/APP-QUIT-CRASH-GUARD.md` | - | I · guard a new version that crashes before main |
| APP-FILE-GONE-WINDOWS | `docs/coda/prompt/APP-FILE-GONE-WINDOWS.md` | - | I · Windows: a mapped file whose disk goes away |
| APP-METHOD-DOC | `docs/coda/prompt/APP-METHOD-DOC.md` | - | I · app Method window lacks the file's recorded method |
| APP-SETTINGS-PROBE | `docs/coda/prompt/APP-SETTINGS-PROBE.md` | - | I · find every panel option that is not remembered |
| APP-INSTALL-OFFLINE | `docs/coda/prompt/APP-INSTALL-OFFLINE.md` | - | I · owner 9 Dec: install from a USB stick with no internet on Windows (offline installer, WebView2 inside), macOS, Linux |
| APP-REAL-WINDOW-CHECKS | `docs/coda/prompt/APP-REAL-WINDOW-CHECKS.md` | - | J · nine real-window checks of app PRs (quit, keys, WebView, narrow, start frames, links, window state, Linux frame) in one pass |
| APP-INSTALLERS-E2E | `docs/coda/prompt/APP-INSTALLERS-E2E.md` | - | J · self-update on macOS/Windows, MSIX install, .deb static CLI, real AppImage update at close |
| NIGHT-REDS-LEFT | `docs/coda/prompt/NIGHT-REDS-LEFT.md` | - | K · `e2e_sw_versione`, `e2e_motore_recupero` cache fill; header shift and Flow tab at 1.2 s (`#pbtools` part fixed by PR 4604) |
| ZIP-E2E | `docs/coda/prompt/ZIP-E2E.md` | - | K · browser test of a real .zip drop on the site |
| CI-LEVERS-MEASURE | `docs/coda/prompt/CI-LEVERS-MEASURE.md` | - | K · measure the CI levers of PR 4449 after 3 days |
| SEC-APP-ORIGIN | `docs/coda/prompt/SEC-APP-ORIGIN.md` | - | K · security check 9 Dec S1, S2, S6 and the CSP `blob:` |
| ERR-REPORT-CLI | `docs/coda/prompt/ERR-REPORT-CLI.md` | - | K · `mzlab-cli report` prints the same anonymous text, opt in |
| SITE-CANCEL-REST | `docs/coda/prompt/SITE-CANCEL-REST.md` | - | L · Cancel leftovers (the worker Cancel PR is on main, PR 4255) |
| EXAMPLES-STORY-TEXT | `docs/coda/prompt/EXAMPLES-STORY-TEXT.md` | - | L · example chips tell one story (flufenacet on TiO2: see, identify, quantify, then a second compound at high resolution) with a short English line each; Italian LEGGIMI becomes English README |
| AUDIT-UI-MENUS-LATER | `docs/coda/prompt/AUDIT-UI-MENUS-LATER.md` | - | L · packages 5-12 of `UI_MENUS_STUDY.md`, one per chat, most-used menus first (owner 9 Dec) |
| DOCS-SHOTS-ALL | `docs/coda/prompt/DOCS-SHOTS-ALL.md` | - | M · user docs screenshots: integration, isotopes, Draw, contaminants, MRM table, HR views, Draw cards |
| AI-FINDABLE | `docs/coda/prompt/AI-FINDABLE.md` | - | M · llms.txt, clear README, question page, monthly check of AI answers |
| EXT-USER-KIT | `docs/coda/prompt/EXT-USER-KIT.md` | - | M · trial and issue form for external labs |
| VALIDATION-STATUS | `docs/coda/prompt/VALIDATION-STATUS.md` | - | M · one page of what is validated, for lab users |
| TUTORIAL-PUBLIC-DATA | `docs/coda/prompt/TUTORIAL-PUBLIC-DATA.md` | - | M · MRM tutorial on public QTRAP data, video script |
| RUST-IMAGE-META | `docs/coda/prompt/RUST-IMAGE-META.md` | - | M · citation metadata in engine-written SVGs |
| READ-SAME-RESULT | `docs/coda/prompt/READ-SAME-RESULT.md` | - | M · paper study 10 Dec: same areas and features from the vendor file and its msconvert mzML |
| WIFF-PUBLIC-SET | `docs/coda/prompt/WIFF-PUBLIC-SET.md` | - | M · paper stage 2: manifest and download script of public .wiff (download on the owner's Mac) |
| WIFF-PWIZ-REPORT | `docs/coda/prompt/WIFF-PWIZ-REPORT.md` | - | M · paper stage 2: mzLab vs msconvert report per .wiff sample |
| QUANT-COMPARE | `docs/coda/prompt/QUANT-COMPARE.md` | - | M · paper stage 3: MRM areas vs Skyline and instrument software |
| PAPER-SPEED-TABLE | `docs/coda/prompt/PAPER-SPEED-TABLE.md` | - | M · paper study 10 Dec: times and memory vs msconvert and ThermoRawFileParser (msconvert run on the owner's Mac if no Docker) |
| FEAT-COMPARE-MIX | `docs/coda/prompt/FEAT-COMPARE-MIX.md` | - | M · paper study 10 Dec: HR features vs MZmine and MS-DIAL on a public standard mixture (journal version) |
| POLARITY-MIXED-MASSACC | `docs/coda/prompt/POLARITY-MIXED-MASSACC.md` | - | A · mass accuracy on a polarity-switching file: one model per polarity, DIA windows grouped per polarity |
| MASSACC-LOCK-INDEX | `docs/coda/prompt/MASSACC-LOCK-INDEX.md` | - | A · the lock mass the method declares reaches the mass-accuracy report |
| FILES-AT-500 | `docs/coda/prompt/FILES-AT-500.md` | - | Z · split Rust files at the 500-line cap |
| APP-KEYS-ZOOM | `docs/coda/prompt/APP-KEYS-ZOOM.md` | - | I · zoom keys in the app key list and shortcuts help |
| RAW-VERSION-NEAREST | `docs/coda/prompt/RAW-VERSION-NEAREST.md` | - | A · tolerance study: Thermo .raw of an unknown version read with the nearest layout, checked |
| MZML-XML-RESYNC | `docs/coda/prompt/MZML-XML-RESYNC.md` | - | A · tolerance study: one broken XML element refuses a whole mzML |
| READ-REPORT-ONE | `docs/coda/prompt/READ-REPORT-ONE.md` | - | A · tolerance study: one read report in site, app, CLI, with "Donate this file" |
| CI-CARGO-NAME-PACKAGES | `docs/coda/prompt/CI-CARGO-NAME-PACKAGES.md` | - | Z · name packages in cargo test commands |
| CLI-PARTIAL-EXIT | `docs/coda/prompt/CLI-PARTIAL-EXIT.md` | - | A · partial read exit status for CLI consumers |
| ISO-FIT-TABLE | `docs/coda/prompt/ISO-FIT-TABLE.md` | - | D · isotope batch over a feature table |
| OLE-CUT-PARTIAL | `docs/coda/prompt/OLE-CUT-PARTIAL.md` | - | A · partial read of truncated OLE files |
| SPEC-AMPLIFY-CHROM | `docs/coda/prompt/SPEC-AMPLIFY-CHROM.md` | - | I · amplify chromatogram regions |
| WATERS-FUNC-NAME | `docs/coda/prompt/WATERS-FUNC-NAME.md` | - | A · Waters function names in the file list; starts after PR 4663 merges |
| LIB-PACK-CHECK | `docs/coda/prompt/LIB-PACK-CHECK.md` | - | F · real MSnLib/GNPS package sizes after the first Pages build with them; after PR 4683 merges |
| LIB-PANEL-ENGINE | `docs/coda/prompt/LIB-PANEL-ENGINE.md` | - | F · library tab search and grouping through libset/libmatch/1, CLI route |
| LIB-ASSIGN | `docs/coda/prompt/LIB-ASSIGN.md` | - | F · assign a candidate with its level, also from a feature-table row |
| LIB-ANALOG-MODE | `docs/coda/prompt/LIB-ANALOG-MODE.md` | - | F · Exact / Analog switch, named mass shift |
| LIB-QUERY-CHECKS | `docs/coda/prompt/LIB-QUERY-CHECKS.md` | - | F · precursor purity and MS1 isotope badge |
| LIB-MIRROR-TOOLS | `docs/coda/prompt/LIB-MIRROR-TOOLS.md` | - | F · loss labels, enlarge, export of the mirror |
| LIB-VERSION-SHOW | `docs/coda/prompt/LIB-VERSION-SHOW.md` | - | F · library version and SHA-256 in tooltip and result |
| LIB-MSN-PANEL | `docs/coda/prompt/LIB-MSN-PANEL.md` | - | F · MSn tree search from the tab |
