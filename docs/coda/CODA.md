# Roadmap queue (CODA)

The queue of ready-to-run roadmap tasks: every row has a ready prompt file. This file holds the FREE rows (`needs first` is `-`); rows waiting on an owner decision, the owner's Mac or another row live in `docs/coda/CODA-2.md` (own 25,600 B cap, same columns, ids unique across both). When a row becomes free, move it here.

## How it works
1. One row is one task; the table below is in launch order, by impact: correctness, lost data, discoverability, the rest, follow-ups, the `raw` commands.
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
| ISO-PATTERN-SPAN | `docs/coda/prompt/ISO-PATTERN-SPAN.md` | - | HRMS audit B7: Br6 pattern cut at M+6 |
| GAPFILL-HEIGHT | `docs/coda/prompt/GAPFILL-HEIGHT.md` | - | HRMS audit B9: gap-filled cells have height 0 |
| BLANK-SUBTRACT-ONCE | `docs/coda/prompt/BLANK-SUBTRACT-ONCE.md` | - | HRMS audit B9: subtract one blank level, not fold x blank |
| POLARITY-MIXED-WARN | `docs/coda/prompt/POLARITY-MIXED-WARN.md` | - | HRMS audit B1: polarity 0 mixes both polarities silently |
| INSILICO-ADDUCT | `docs/coda/prompt/INSILICO-ADDUCT.md` | - | HRMS audit A: in silico reads every precursor as [M+H]+/[M-H]- |
| MS2-LINK-POLARITY | `docs/coda/prompt/MS2-LINK-POLARITY.md` | - | suspect of 7 Dec: MS2 links of the opposite polarity |
| RAW-PRM-DIA-KIND | `docs/coda/prompt/RAW-PRM-DIA-KIND.md` | - | Orbitrap study: PRM read as infusion, DIA as DDA |
| RAW-SCAN-HEADERS-HR | `docs/coda/prompt/RAW-SCAN-HEADERS-HR.md` | - | Orbitrap study: resolving power, observed m/z range, fileContent, PDA |
| COMMUNITY-CONTRIB | `docs/coda/prompt/COMMUNITY-CONTRIB.md` | - | preprint invites a community: simple CONTRIBUTING, file-offer issue form, labels, send-files page |
| AGILENT-EMPTY-WRITE | `docs/coda/prompt/AGILENT-EMPTY-WRITE.md` | - | write Agilent scans without peaks as empty spectra, like msconvert |
| SITE-CANCEL-REST | `docs/coda/prompt/SITE-CANCEL-REST.md` | - | Cancel leftovers (the worker Cancel PR is on main, PR 4255) |
| SITE-NAME-SUSPECTS | `docs/coda/prompt/SITE-NAME-SUSPECTS.md` | - | two suspected file-name bugs |
| DRAW-HIDDEN-START | `docs/coda/prompt/DRAW-HIDDEN-START.md` | - | lazy frame when Draw is hidden |
| DRAW-RETRY-LEAKS | `docs/coda/prompt/DRAW-RETRY-LEAKS.md` | - | doubles after Try again |
| NIGHT-FLAKES-RECHECK | `docs/coda/prompt/NIGHT-FLAKES-RECHECK.md` | - | night-only reds named in PRs 4225, 4242, 4281 |
| NIGHT-SW-CACHE-FILL | `docs/coda/prompt/NIGHT-SW-CACHE-FILL.md` | - | `e2e_sw_versione`, `e2e_motore_recupero` red alone (cache 755 of 872 files) |
| NIGHT-HEADER-SHIFT | `docs/coda/prompt/NIGHT-HEADER-SHIFT.md` | - | header/first drawing moves (4 e2e); Flow tab appears at 1.2 s though Flow must stay hidden |
| NIGHT-SINGLE-REDS | `docs/coda/prompt/NIGHT-SINGLE-REDS.md` | - | five e2e reds, causes not found |
| ROW-TRACES-HR-WINDOW | `docs/coda/prompt/ROW-TRACES-HR-WINDOW.md` | - | `row_traces/2` 5 ppm vs 15 ppm of `row/2` summaries (owner rule 9 Dec: aligning bytes allowed) |
| PROV-PROOF-PER-FILE | `docs/coda/prompt/PROV-PROOF-PER-FILE.md` | - | detection proof names each file (owner rule 9 Dec) |
| ITALIAN-SAVED-KEYS | `docs/coda/prompt/ITALIAN-SAVED-KEYS.md` | - | S4: Italian saved keys (owner rule 9 Dec) |
| ESTIMATE-PRESET-CURRENT | `docs/coda/prompt/ESTIMATE-PRESET-CURRENT.md` | - | `estimate` shows the value a named preset writes (owner rule 9 Dec) |
| RUN-DIGEST-REPORT | `docs/coda/prompt/RUN-DIGEST-REPORT.md` | - | `digest` in `run-report/2` (owner rule 9 Dec) |
| DEB-CLI-HEADLESS | `docs/coda/prompt/DEB-CLI-HEADLESS.md` | - | `mzlab cli` from the .deb needs GTK |
| HALO-HOMOLOG-GROUPS | `docs/coda/prompt/HALO-HOMOLOG-GROUPS.md` | - | Gemini idea 1: Cl/Br groups, CH2/CF2 series |
| BP4NTA-REPORT | `docs/coda/prompt/BP4NTA-REPORT.md` | - | Gemini idea 2: BP4NTA sheet, PFAS confidence scale |
| FEATURE-TRENDS-PRIORITY | `docs/coda/prompt/FEATURE-TRENDS-PRIORITY.md` | - | Gemini idea 3: trends and priority across samples |
| PQN-NORM | `docs/coda/prompt/PQN-NORM.md` | - | FLOW_GAPS: PQN normalisation |
| HAZARD-EXECUTOR | `docs/coda/prompt/HAZARD-EXECUTOR.md` | - | FLOW_GAPS: `annot.hazard` executor |
| LIBSET-TABLE-MATCH | `docs/coda/prompt/LIBSET-TABLE-MATCH.md` | - | several libraries at once, duplicates grouped |
| FBMN-BUNDLE | `docs/coda/prompt/FBMN-BUNDLE.md` | - | FLOW_GAPS: GNPS FBMN export bundle |
| NORM-MULTI-ISTD | `docs/coda/prompt/NORM-MULTI-ISTD.md` | - | several internal standards (PR 4289 open) |
| ROW-TAGS | `docs/coda/prompt/ROW-TAGS.md` | - | user tags on rows, filter by tag |
| BASELINE-ARPLS | `docs/coda/prompt/BASELINE-ARPLS.md` | - | arPLS baseline |
| ION-RATIO-SITE | `docs/coda/prompt/ION-RATIO-SITE.md` | - | owner 8 Dec: show the EU ion-ratio check in the interface |
| ISOTOPES-ALL-NATURAL | `docs/coda/prompt/ISOTOPES-ALL-NATURAL.md` | - | isotopes of Pt, Pd, W, Gd and ~20 more natural elements |
| TEXT-READ-CORE | `docs/coda/prompt/TEXT-READ-CORE.md` | - | one `read/1` reader in Rust |
| M3D-CLEAN-DEFAULTS | `docs/coda/prompt/M3D-CLEAN-DEFAULTS.md` | - | 3D: background off, one colour (UI) |
| M3D-MAC-TITLEBAR | `docs/coda/prompt/M3D-MAC-TITLEBAR.md` | - | 3D: Mac traffic lights over the read-out |
| M3D-APPLY-RANGE | `docs/coda/prompt/M3D-APPLY-RANGE.md` | - | 3D: typed m/z range ignored? check |
| MAP-FEATURE-TABLE | `docs/coda/prompt/MAP-FEATURE-TABLE.md` | - | feature table built from the map (UI) |
| MAP-TREND-MARKERS | `docs/coda/prompt/MAP-TREND-MARKERS.md` | - | map markers by trend against time 0 (UI) |
| FILE-RESPONSE-EVIDENCE | `docs/coda/prompt/FILE-RESPONSE-EVIDENCE.md` | - | per-file response factor as evidence |
| PARAM-OPTIMIZE-SITE | `docs/coda/prompt/PARAM-OPTIMIZE-SITE.md` | - | «Try variants» in the estimate panel |
| ISO-MATCH-ENGINE | `docs/coda/prompt/ISO-MATCH-ENGINE.md` | - | isotope pattern vs measured spectrum, stick by stick (engine, CLI) |
| SELFUPDATE-MAC-WIN-E2E | `docs/coda/prompt/SELFUPDATE-MAC-WIN-E2E.md` | - | self-update test on macOS and Windows |
| APP-EXTERNAL-LINKS | `docs/coda/prompt/APP-EXTERNAL-LINKS.md` | - | links open in the system browser, one handler |
| APP-MIN-SIZE-SNAP | `docs/coda/prompt/APP-MIN-SIZE-SNAP.md` | - | minimum size lets the window take half a laptop screen |
| APP-INSTALL-OFFLINE | `docs/coda/prompt/APP-INSTALL-OFFLINE.md` | - | owner 9 Dec: install from a USB stick with no internet on Windows (offline installer, WebView2 inside), macOS, Linux |
| APP-RECENT-FILES | `docs/coda/prompt/APP-RECENT-FILES.md` | - | recent files on the start page, Open Recent, Dock and jump list |
| APP-RESUME-SESSION | `docs/coda/prompt/APP-RESUME-SESSION.md` | - | owner 9 Dec: a «Reopen last session» button on the start page (app still starts empty) |
| APP-WEBVIEW-MANNERS | `docs/coda/prompt/APP-WEBVIEW-MANNERS.md` | - | no browser menu, reload keys, pinch zoom or drag ghosts in the app |
| APP-WIN-CAPTION-NATIVE | `docs/coda/prompt/APP-WIN-CAPTION-NATIVE.md` | - | Windows header with Snap Layouts, system menu, inactive look |
| APP-KEYS-WIN-LINUX | `docs/coda/prompt/APP-KEYS-WIN-LINUX.md` | - | Ctrl keys of the macOS menu on Windows and Linux (waits for PR 4357) |
| APP-BUSY-AWAKE | `docs/coda/prompt/APP-BUSY-AWAKE.md` | - | no throttling or idle sleep while a job runs |
| APP-JOB-DONE-SIGNAL | `docs/coda/prompt/APP-JOB-DONE-SIGNAL.md` | - | progress on the Dock / taskbar icon, one sign when a job ends |
| APP-START-NO-FLASH | `docs/coda/prompt/APP-START-NO-FLASH.md` | - | window opens in the theme's colours, native parts follow the theme |
| APP-THEME-DEFAULT-AUTO | `docs/coda/prompt/APP-THEME-DEFAULT-AUTO.md` | - | owner 9 Dec: new installs follow the system's light or dark mode, after a dark-theme check |
| APP-SAVE-FEEDBACK | `docs/coda/prompt/APP-SAVE-FEEDBACK.md` | - | every export says where it went, Show in folder |
| APP-LINUX-FRAME-CHECK | `docs/coda/prompt/APP-LINUX-FRAME-CHECK.md` | - | frameless window on GNOME / KDE (resize, shadow, tiling) |
| APP-A11Y-OS-FOLLOW | `docs/coda/prompt/APP-A11Y-OS-FOLLOW.md` | - | app follows OS contrast, motion, text scale; window buttons by keyboard |
| FILES-AT-500 | `docs/coda/prompt/FILES-AT-500.md` | - | split Rust files at the 500-line cap |
| CONTROLLA-BASE-NARROW | `docs/coda/prompt/CONTROLLA-BASE-NARROW.md` | - | shrink the size base of `controlla.py` |
| CLI-ARGS-PAIRS | `docs/coda/prompt/CLI-ARGS-PAIRS.md` | - | one argument reader for three command pairs |
| RELEASE-WEEKLY | `docs/coda/prompt/RELEASE-WEEKLY.md` | - | automatic release; owner 8 Dec: daily for now, cadence as a parameter |
| SWH-SAVE-AUTO | `docs/coda/prompt/SWH-SAVE-AUTO.md` | - | Software Heritage save after each release |
| EXT-USER-KIT | `docs/coda/prompt/EXT-USER-KIT.md` | - | trial and issue form for external labs |
| LEGAL-NOTICES | `docs/coda/prompt/LEGAL-NOTICES.md` | - | trademark, no-affiliation and reader-method notice |
| VALIDATION-STATUS | `docs/coda/prompt/VALIDATION-STATUS.md` | - | one page of what is validated, for lab users |
| TUTORIAL-PUBLIC-DATA | `docs/coda/prompt/TUTORIAL-PUBLIC-DATA.md` | - | MRM tutorial on public QTRAP data, video script |
| CODEMETA-REGISTRIES | `docs/coda/prompt/CODEMETA-REGISTRIES.md` | - | codemeta.json and bio.tools entry from CITATION.cff |
| PRIVACY-ASSISTANT | `docs/coda/prompt/PRIVACY-ASSISTANT.md` | - | privacy text and CSP test ready before the assistant opens |
| WIFF-PUBLIC-SET | `docs/coda/prompt/WIFF-PUBLIC-SET.md` | - | paper stage 2: manifest and download script of public .wiff (download on the owner's Mac) |
| WIFF-PWIZ-REPORT | `docs/coda/prompt/WIFF-PWIZ-REPORT.md` | - | paper stage 2: mzLab vs msconvert report per .wiff sample |
| QUANT-COMPARE | `docs/coda/prompt/QUANT-COMPARE.md` | - | paper stage 3: MRM areas vs Skyline and instrument software |
| READ-SAME-RESULT | `docs/coda/prompt/READ-SAME-RESULT.md` | - | paper study 10 Dec: same areas and features from the vendor file and its msconvert mzML |
| PAPER-SPEED-TABLE | `docs/coda/prompt/PAPER-SPEED-TABLE.md` | - | paper study 10 Dec: times and memory vs msconvert and ThermoRawFileParser (msconvert run on the owner's Mac if no Docker) |
| FEAT-COMPARE-MIX | `docs/coda/prompt/FEAT-COMPARE-MIX.md` | - | paper study 10 Dec: HR features vs MZmine and MS-DIAL on a public standard mixture (journal version) |
| THERMO-SCAN-TERMS | `docs/coda/prompt/THERMO-SCAN-TERMS.md` | - | per-scan terms msconvert writes and mzLab does not (resolving power, observed m/z range, fileContent) |
| MAP-CASCADE | `docs/coda/prompt/MAP-CASCADE.md` | - | chromatogram cascade view of the map, an extra view (UI) |
| NA-CELL-SNR | `docs/coda/prompt/NA-CELL-SNR.md` | - | AU-3: per-cell S/N in the aligned CSV and the `.mzfeat` store |
| TRACE-DEFAULT-CAP | `docs/coda/prompt/TRACE-DEFAULT-CAP.md` | - | default point cap of `trace chrom`, a flag for the whole trace |
| AUDIT-UI-MENUS-LATER | `docs/coda/prompt/AUDIT-UI-MENUS-LATER.md` | - | packages 5-12 of `UI_MENUS_STUDY.md`, one per chat, most-used menus first (owner 9 Dec) |
| ABOUT-LEGAL-LINE | `docs/coda/prompt/ABOUT-LEGAL-LINE.md` | - | intended use and LEGAL.md link in the About box and `--version` (after PRs 4405, 4406, 4416) |
| THIRD-PARTY-FULL | `docs/coda/prompt/THIRD-PARTY-FULL.md` | - | generated notices of all crates and Ketcher npm packages in site, app, CLI |
| APP-QUIT-JOBS | `docs/coda/prompt/APP-QUIT-JOBS.md` | - | app close: ask before quitting while a conversion, feature run, Flow run or export is running |
| APP-QUIT-RESULTS | `docs/coda/prompt/APP-QUIT-RESULTS.md` | - | app close: ask Save / Do not save / Cancel for results and tables not exported (one shared dirty registry, Draw first) |
| APP-SETTINGS-KEPT | `docs/coda/prompt/APP-SETTINGS-KEPT.md` | - | app and site: every setting remembered by itself, inventory and a pin test |
| APP-QUIT-REAL-WINDOW | `docs/coda/prompt/APP-QUIT-REAL-WINDOW.md` | - | app close: test the Draw close question in a real window and write the hand check for Cmd+Q |
| MAP-CASCADE-FIGURE | `docs/coda/prompt/MAP-CASCADE-FIGURE.md` | - | `trace cascade --figure`: ridgeline as SVG/PNG from the CLI, drawing moved to Rust |
| MASSCAL-BOTH-POL | `docs/coda/prompt/MASSCAL-BOTH-POL.md` | - | Check calibration panel shows only the first polarity of a switching file |
| DRAW-HIDDEN-LAYOUT | `docs/coda/prompt/DRAW-HIDDEN-LAYOUT.md` | - | Ketcher: start from a hidden Draw page with a real size, keep bars and zoom |
| DOCS-SHOTS-MORE | `docs/coda/prompt/DOCS-SHOTS-MORE.md` | - | user docs: scripted screenshots for integration, isotopes, Draw, contaminants, MRM table |
| DOCS-SEARCH | `docs/coda/prompt/DOCS-SEARCH.md` | - | user docs: a search box over all pages, small static index, no network |
| DOCS-CLI-REFERENCE | `docs/coda/prompt/DOCS-CLI-REFERENCE.md` | - | user docs: one generated reference page per mzlab-cli command family |
| DOCS-HR-VIEWS | `docs/coda/prompt/DOCS-HR-VIEWS.md` | - | user docs: pages for the high-resolution views reachable in the interface (blank, PCA, PFAS, MSn tree) |
| DOCS-DRAW-TOOLS | `docs/coda/prompt/DOCS-DRAW-TOOLS.md` | - | user docs: Draw tools in depth (checks, CIP, substructure, evidence, fragments) |
| AGILENT-QQQ-SPECTRA | `docs/coda/prompt/AGILENT-QQQ-SPECTRA.md` | - | Agilent QqQ full-scan and product-ion scans written as spectra, like msconvert |
| AGILENT-FMT-BLOCKS | `docs/coda/prompt/AGILENT-FMT-BLOCKS.md` | - | Agilent format 2/3 blocks of other sizes (pwiz PIscan, NL, MS2 SIM runs refused) |
| EXAMPLES-STORY-TEXT | `docs/coda/prompt/EXAMPLES-STORY-TEXT.md` | - | example chips tell one story (flufenacet on TiO2: see, identify, quantify, then a second compound at high resolution) with a short English line each; Italian LEGGIMI becomes English README |
| EXAMPLES-MRM-SAMPLES | `docs/coda/prompt/EXAMPLES-MRM-SAMPLES.md` | - | MRM example gets the samples at 0-30 min so the calibration line can be used |
| EXAMPLES-HR-SERIES | `docs/coda/prompt/EXAMPLES-HR-SERIES.md` | - | HRMS example cut to two centroided timolol files (0 and 10 min) so the compound shows, without the earlier meaningless signals |
| WIFF-EPI-TIC | `docs/coda/prompt/WIFF-EPI-TIC.md` | - | 3200 QTRAP EPI file: msconvert writes a TIC chromatogram, mzLab does not (found by the rtmsEcho cross-check) |
| ZIP-OPEN | `docs/coda/prompt/ZIP-OPEN.md` | - | open spectrometry files inside a .zip (site, app, CLI) |
| DIALOG-DIRTY | `docs/coda/prompt/DIALOG-DIRTY.md` | - | dialogs with unsaved work ask before closing |
| RAW-MS2-FIND-FILES | `docs/coda/prompt/RAW-MS2-FIND-FILES.md` | - | `raw ms2 find` over many files in one call |
| SEARCH-NAMES-ROUTE | `docs/coda/prompt/SEARCH-NAMES-ROUTE.md` | - | formula-dialog names and search box read through one route |
| STORE-MSIX-E2E | `docs/coda/prompt/STORE-MSIX-E2E.md` | - | Windows job installs the MSIX and starts the app through it |
| CI-CARGO-TESTS-BY-CRATE | `docs/coda/prompt/CI-CARGO-TESTS-BY-CRATE.md` | - | cargo tests by changed crate, not all 183 |
| CI-CANCELLED-RUNS | `docs/coda/prompt/CI-CANCELLED-RUNS.md` | - | why cancelled and merge-main runs cost hours |
| CI-LEVERS-MEASURE | `docs/coda/prompt/CI-LEVERS-MEASURE.md` | - | measure the CI levers of PR 4449 after 3 days |
| EXT-ROW-EXTRA | `docs/coda/prompt/EXT-ROW-EXTRA.md` | - | site `.raw` index asks the module for light extras only |
| ERR-REPORT-CLI | `docs/coda/prompt/ERR-REPORT-CLI.md` | - | `mzlab-cli report` prints the same anonymous text, opt in |
| DEB-CLI-FIRST-RUN | `docs/coda/prompt/DEB-CLI-FIRST-RUN.md` | - | check the .deb with the static CLI on the first main run |
| PARAMS-EMPTY-FILE | `docs/coda/prompt/PARAMS-EMPTY-FILE.md` | - | an empty `--params` file is a usage error, exit 2 |
| APP-WINDOW-STATE-MAC-WIN | `docs/coda/prompt/APP-WINDOW-STATE-MAC-WIN.md` | - | window size and place kept: check on real macOS and Windows |
| SEARCH-MZ-IN-SPECTRUM | `docs/coda/prompt/SEARCH-MZ-IN-SPECTRUM.md` | - | typed m/z: say if the open spectrum holds it |
| APP-METHOD-DOC | `docs/coda/prompt/APP-METHOD-DOC.md` | - | app Method window lacks the file's recorded method |
| DOI-ORCID-FILL | `docs/coda/prompt/DOI-ORCID-FILL.md` | - | set the DOI and ORCID in cite.rs and CITATION.cff |
| RUST-IMAGE-META | `docs/coda/prompt/RUST-IMAGE-META.md` | - | citation metadata in engine-written SVGs |
| APP-LINKS-MAC-WIN-CHECK | `docs/coda/prompt/APP-LINKS-MAC-WIN-CHECK.md` | - | outside links in the real macOS and Windows windows |
| THERMO-SCAN-TERMS-REST | `docs/coda/prompt/THERMO-SCAN-TERMS-REST.md` | - | Thermo mzML: resolving power, PDA, precursor intensity, LTQ FT |
| THERMO-FILTER-REST | `docs/coda/prompt/THERMO-FILTER-REST.md` | - | Thermo filter: Stellar decimals, GC TSQ 9000 filter, lock |
| APP-QUIT-REAL-APPIMAGE | `docs/coda/prompt/APP-QUIT-REAL-APPIMAGE.md` | - | real AppImage: install at close, reopen, rollback |
| APP-QUIT-CRASH-GUARD | `docs/coda/prompt/APP-QUIT-CRASH-GUARD.md` | - | guard a new version that crashes before main |
| APP-FILE-GONE-WINDOWS | `docs/coda/prompt/APP-FILE-GONE-WINDOWS.md` | - | Windows: a mapped file whose disk goes away |
| CLI-SCHEMA-REST | `docs/coda/prompt/CLI-SCHEMA-REST.md` | - | `schema` key in `dad delay`, `peak table --auto` |
| KINCLASS-TEST-TIMES | `docs/coda/prompt/KINCLASS-TEST-TIMES.md` | - | kinetic-class tests give the treated file a time |
| RAW-OPEN-PREVIEW-APP | `docs/coda/prompt/RAW-OPEN-PREVIEW-APP.md` | - | app: early TIC of a `.raw` from the scan head |
| XIC-BEFORE-INDEX-ASK | `docs/coda/prompt/XIC-BEFORE-INDEX-ASK.md` | - | several ions and formulas in the XIC before the index |
| LIB-WASM-ROOM | `docs/coda/prompt/LIB-WASM-ROOM.md` | - | `librerie` module room again (318 B under cap) |
| SEC-APP-PATHS | `docs/coda/prompt/SEC-APP-PATHS.md` | - | security check 9 Dec: window opens only files of the native drop, app origin only (S1, S2, S6) |
| SEC-FEEDBACK-WORKER | `docs/coda/prompt/SEC-FEEDBACK-WORKER.md` | - | security check 9 Dec: no-account form Worker with rate limit and defanged text; start after PR 4438 merges |
| SEC-INPUT-BOUNDS | `docs/coda/prompt/SEC-INPUT-BOUNDS.md` | - | security check 9 Dec: Agilent declared counts and upload total checked before they size anything (S5) |
| SEC-CSP-BLOB | `docs/coda/prompt/SEC-CSP-BLOB.md` | - | security check 9 Dec: no `blob:` in `script-src` |
| SEC-PIP-PINS | `docs/coda/prompt/SEC-PIP-PINS.md` | - | security check 9 Dec: hashed pip pins in the release jobs (C4) |
| WIFF-IDA-PRECURSOR | `docs/coda/prompt/WIFF-IDA-PRECURSOR.md` | - | SCIEX audit 10 Dec: IDA product-ion scans get precursor m/z, intensity, charge (decoder exists, not called) |
| WIFF-SCAN-FAST | `docs/coda/prompt/WIFF-SCAN-FAST.md` | - | SCIEX audit 10 Dec: faster `.wiff.scan` decoding, same bytes (slowest reader per MB) |
| WIFF-PROBE-LIGHT | `docs/coda/prompt/WIFF-PROBE-LIGHT.md` | - | SCIEX audit 10 Dec: site probe reads heads only, not all of sample 0 |
| WIFF-WEB-EXTERNAL | `docs/coda/prompt/WIFF-WEB-EXTERNAL.md` | - | SCIEX audit 10 Dec: site reads every SCIEX `.wiff` as binary, no intermediate mzML in OPFS |
| WIFF-OLE-FAST | `docs/coda/prompt/WIFF-OLE-FAST.md` | - | SCIEX audit 10 Dec: OLE2 sector runs, indexed streams, one `method_no` |
| WIFF-SMRM-MEMORY | `docs/coda/prompt/WIFF-SMRM-MEMORY.md` | - | SCIEX audit 10 Dec: scheduled MRM keeps one time vector, not one per transition |
