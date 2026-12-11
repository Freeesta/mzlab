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
| MS2-LINK-POLARITY | `docs/coda/prompt/MS2-LINK-POLARITY.md` | - | suspect of 7 Dec: MS2 links of the opposite polarity |
| COMMUNITY-CONTRIB | `docs/coda/prompt/COMMUNITY-CONTRIB.md` | - | preprint invites a community: simple CONTRIBUTING, file-offer issue form, labels, send-files page |
| AGILENT-EMPTY-WRITE | `docs/coda/prompt/AGILENT-EMPTY-WRITE.md` | - | write Agilent scans without peaks as empty spectra, like msconvert |
| SITE-CANCEL-REST | `docs/coda/prompt/SITE-CANCEL-REST.md` | - | Cancel leftovers (the worker Cancel PR is on main, PR 4255) |
| NIGHT-FLAKES-RECHECK | `docs/coda/prompt/NIGHT-FLAKES-RECHECK.md` | - | night-only reds named in PRs 4225, 4242, 4281 |
| NIGHT-SW-CACHE-FILL | `docs/coda/prompt/NIGHT-SW-CACHE-FILL.md` | - | `e2e_sw_versione`, `e2e_motore_recupero` red alone (cache 755 of 872 files) |
| NIGHT-HEADER-SHIFT | `docs/coda/prompt/NIGHT-HEADER-SHIFT.md` | - | header/first drawing moves (4 e2e); Flow tab appears at 1.2 s though Flow must stay hidden |
| NIGHT-SINGLE-REDS | `docs/coda/prompt/NIGHT-SINGLE-REDS.md` | - | five e2e reds, causes not found |
| ROW-TRACES-HR-WINDOW | `docs/coda/prompt/ROW-TRACES-HR-WINDOW.md` | - | `row_traces/2` 5 ppm vs 15 ppm of `row/2` summaries (owner rule 9 Dec: aligning bytes allowed) |
| PROV-PROOF-PER-FILE | `docs/coda/prompt/PROV-PROOF-PER-FILE.md` | - | detection proof names each file (owner rule 9 Dec) |
| DEB-CLI-HEADLESS | `docs/coda/prompt/DEB-CLI-HEADLESS.md` | - | `mzlab cli` from the .deb needs GTK |
| PQN-NORM | `docs/coda/prompt/PQN-NORM.md` | - | FLOW_GAPS: PQN normalisation |
| HAZARD-EXECUTOR | `docs/coda/prompt/HAZARD-EXECUTOR.md` | - | FLOW_GAPS: `annot.hazard` executor |
| LIBSET-TABLE-MATCH | `docs/coda/prompt/LIBSET-TABLE-MATCH.md` | - | several libraries at once, duplicates grouped |
| FBMN-BUNDLE | `docs/coda/prompt/FBMN-BUNDLE.md` | - | FLOW_GAPS: GNPS FBMN export bundle |
| NORM-MULTI-ISTD | `docs/coda/prompt/NORM-MULTI-ISTD.md` | - | several internal standards (PR 4289 open) |
| BASELINE-ARPLS | `docs/coda/prompt/BASELINE-ARPLS.md` | - | arPLS baseline |
| ION-RATIO-SITE | `docs/coda/prompt/ION-RATIO-SITE.md` | - | owner 8 Dec: show the EU ion-ratio check in the interface |
| M3D-CLEAN-DEFAULTS | `docs/coda/prompt/M3D-CLEAN-DEFAULTS.md` | - | 3D: background off, one colour (UI) |
| M3D-MAC-TITLEBAR | `docs/coda/prompt/M3D-MAC-TITLEBAR.md` | - | 3D: Mac traffic lights over the read-out |
| MAP-TREND-MARKERS | `docs/coda/prompt/MAP-TREND-MARKERS.md` | - | map markers by trend against time 0 (UI) |
| FILE-RESPONSE-EVIDENCE | `docs/coda/prompt/FILE-RESPONSE-EVIDENCE.md` | - | per-file response factor as evidence |
| PARAM-OPTIMIZE-SITE | `docs/coda/prompt/PARAM-OPTIMIZE-SITE.md` | - | «Try variants» in the estimate panel |
| ISO-MATCH-ENGINE | `docs/coda/prompt/ISO-MATCH-ENGINE.md` | - | isotope pattern vs measured spectrum, stick by stick (engine, CLI) |
| SELFUPDATE-MAC-WIN-E2E | `docs/coda/prompt/SELFUPDATE-MAC-WIN-E2E.md` | - | self-update test on macOS and Windows |
| APP-INSTALL-OFFLINE | `docs/coda/prompt/APP-INSTALL-OFFLINE.md` | - | owner 9 Dec: install from a USB stick with no internet on Windows (offline installer, WebView2 inside), macOS, Linux |
| APP-RESUME-SESSION | `docs/coda/prompt/APP-RESUME-SESSION.md` | - | owner 9 Dec: a «Reopen last session» button on the start page (app still starts empty) |
| APP-WIN-CAPTION-NATIVE | `docs/coda/prompt/APP-WIN-CAPTION-NATIVE.md` | - | Windows header with Snap Layouts, system menu, inactive look |
| APP-BUSY-AWAKE | `docs/coda/prompt/APP-BUSY-AWAKE.md` | - | no throttling or idle sleep while a job runs |
| APP-JOB-DONE-SIGNAL | `docs/coda/prompt/APP-JOB-DONE-SIGNAL.md` | - | progress on the Dock / taskbar icon, one sign when a job ends |
| APP-THEME-DEFAULT-AUTO | `docs/coda/prompt/APP-THEME-DEFAULT-AUTO.md` | - | owner 9 Dec: new installs follow the system's light or dark mode, after a dark-theme check |
| APP-SAVE-FEEDBACK | `docs/coda/prompt/APP-SAVE-FEEDBACK.md` | - | every export says where it went, Show in folder |
| APP-LINUX-FRAME-CHECK | `docs/coda/prompt/APP-LINUX-FRAME-CHECK.md` | - | frameless window on GNOME / KDE (resize, shadow, tiling) |
| APP-A11Y-OS-FOLLOW | `docs/coda/prompt/APP-A11Y-OS-FOLLOW.md` | - | app follows OS contrast, motion, text scale; window buttons by keyboard |
| FILES-AT-500 | `docs/coda/prompt/FILES-AT-500.md` | - | split Rust files at the 500-line cap |
| RELEASE-WEEKLY | `docs/coda/prompt/RELEASE-WEEKLY.md` | - | automatic release; owner 8 Dec: daily for now, cadence as a parameter |
| SWH-SAVE-AUTO | `docs/coda/prompt/SWH-SAVE-AUTO.md` | - | Software Heritage save after each release |
| EXT-USER-KIT | `docs/coda/prompt/EXT-USER-KIT.md` | - | trial and issue form for external labs |
| VALIDATION-STATUS | `docs/coda/prompt/VALIDATION-STATUS.md` | - | one page of what is validated, for lab users |
| TUTORIAL-PUBLIC-DATA | `docs/coda/prompt/TUTORIAL-PUBLIC-DATA.md` | - | MRM tutorial on public QTRAP data, video script |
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
| AUDIT-UI-MENUS-LATER | `docs/coda/prompt/AUDIT-UI-MENUS-LATER.md` | - | packages 5-12 of `UI_MENUS_STUDY.md`, one per chat, most-used menus first (owner 9 Dec) |
| APP-QUIT-RESULTS | `docs/coda/prompt/APP-QUIT-RESULTS.md` | - | app close: ask Save / Do not save / Cancel for results and tables not exported (one shared dirty registry, Draw first) |
| APP-ENGINE-WASM-GAP | `docs/coda/prompt/APP-ENGINE-WASM-GAP.md` | - | engine audit 3.1: peak labels, peak quality and background in an offline app need the site's engine module, which the binary lacks |
| COMP-GRID-INNER | `docs/coda/prompt/COMP-GRID-INNER.md` | - | engine audit 4.1: formula search spends its time in the carbon loop (15 ms per m/z), same bytes several times faster |
| CENTROID-SAMPLE-DECODE | `docs/coda/prompt/CENTROID-SAMPLE-DECODE.md` | - | engine audit 4.2: profile to centroid decodes every spectrum twice, measure then decode the sample only |
| RAW-SIDECAR-INDEX | `docs/coda/prompt/RAW-SIDECAR-INDEX.md` | - | engine audit 2.2: lazy raw modules reopen the .mzidx on every request, measure then keep it open |
| APP-QUIT-REAL-WINDOW | `docs/coda/prompt/APP-QUIT-REAL-WINDOW.md` | - | app close: test the Draw close question in a real window and write the hand check for Cmd+Q |
| MAP-CASCADE-FIGURE | `docs/coda/prompt/MAP-CASCADE-FIGURE.md` | - | `trace cascade --figure`: ridgeline as SVG/PNG from the CLI, drawing moved to Rust |
| MASSCAL-BOTH-POL | `docs/coda/prompt/MASSCAL-BOTH-POL.md` | - | Check calibration panel shows only the first polarity of a switching file |
| DOCS-SHOTS-MORE | `docs/coda/prompt/DOCS-SHOTS-MORE.md` | - | user docs: scripted screenshots for integration, isotopes, Draw, contaminants, MRM table |
| AGILENT-QQQ-SPECTRA | `docs/coda/prompt/AGILENT-QQQ-SPECTRA.md` | - | Agilent QqQ full-scan and product-ion scans written as spectra, like msconvert |
| AGILENT-FMT-BLOCKS | `docs/coda/prompt/AGILENT-FMT-BLOCKS.md` | - | Agilent format 2/3 blocks of other sizes (pwiz PIscan, NL, MS2 SIM runs refused) |
| EXAMPLES-STORY-TEXT | `docs/coda/prompt/EXAMPLES-STORY-TEXT.md` | - | example chips tell one story (flufenacet on TiO2: see, identify, quantify, then a second compound at high resolution) with a short English line each; Italian LEGGIMI becomes English README |
| EXAMPLES-HR-SERIES | `docs/coda/prompt/EXAMPLES-HR-SERIES.md` | - | HRMS example cut to two centroided timolol files (0 and 10 min) so the compound shows, without the earlier meaningless signals |
| WIFF-EPI-TIC | `docs/coda/prompt/WIFF-EPI-TIC.md` | - | 3200 QTRAP EPI file: msconvert writes a TIC chromatogram, mzLab does not (found by the rtmsEcho cross-check) |
| DIALOG-DIRTY | `docs/coda/prompt/DIALOG-DIRTY.md` | - | dialogs with unsaved work ask before closing |
| RAW-MS2-FIND-FILES | `docs/coda/prompt/RAW-MS2-FIND-FILES.md` | - | `raw ms2 find` over many files in one call |
| SEARCH-NAMES-ROUTE | `docs/coda/prompt/SEARCH-NAMES-ROUTE.md` | - | formula-dialog names and search box read through one route |
| STORE-MSIX-E2E | `docs/coda/prompt/STORE-MSIX-E2E.md` | - | Windows job installs the MSIX and starts the app through it |
| CI-CARGO-TESTS-BY-CRATE | `docs/coda/prompt/CI-CARGO-TESTS-BY-CRATE.md` | - | cargo tests by changed crate, not all 183 |
| CI-LEVERS-MEASURE | `docs/coda/prompt/CI-LEVERS-MEASURE.md` | - | measure the CI levers of PR 4449 after 3 days |
| EXT-ROW-EXTRA | `docs/coda/prompt/EXT-ROW-EXTRA.md` | - | site `.raw` index asks the module for light extras only |
| SITE-READ-DIRECT | `docs/coda/prompt/SITE-READ-DIRECT.md` | - | raw readers audit: Waters, Bruker, Agilent, Shimadzu in the site without the mzML copy in OPFS |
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
| SEC-CSP-BLOB | `docs/coda/prompt/SEC-CSP-BLOB.md` | - | security check 9 Dec: no `blob:` in `script-src` |
| SEC-PIP-PINS | `docs/coda/prompt/SEC-PIP-PINS.md` | - | security check 9 Dec: hashed pip pins in the release jobs (C4) |
| APP-KEYS-HELP | `docs/coda/prompt/APP-KEYS-HELP.md` | - | shortcuts help shows the app keys with the right modifier per system |
| APP-KEYS-REAL-WINDOW | `docs/coda/prompt/APP-KEYS-REAL-WINDOW.md` | - | hand check of the app keys in real Windows and Linux windows |
| APP-QUIT-JOBS-SITE | `docs/coda/prompt/APP-QUIT-JOBS-SITE.md` | - | site: beforeunload prompt while a job runs |
| APP-QUIT-JOBS-REAL | `docs/coda/prompt/APP-QUIT-JOBS-REAL.md` | - | try the quit question in real windows |
| APP-WEBVIEW-REAL-WINDOW | `docs/coda/prompt/APP-WEBVIEW-REAL-WINDOW.md` | - | real-window checks of context menu, F5 and Print |
| DOCS-HR-VIEWS-SHOTS | `docs/coda/prompt/DOCS-HR-VIEWS-SHOTS.md` | - | manual screenshots of the HR views (needs a browser run) |
| DOCS-DRAW-SHOTS | `docs/coda/prompt/DOCS-DRAW-SHOTS.md` | - | manual screenshots of the Draw cards (needs a browser run) |
| FT-LOBE-LOG | `docs/coda/prompt/FT-LOBE-LOG.md` | - | align log names the rows dropped as side lobes |
| RT-WARP-REPORT | `docs/coda/prompt/RT-WARP-REPORT.md` | - | the RT correction says what it did |
| THIRD-PARTY-KETCHER | `docs/coda/prompt/THIRD-PARTY-KETCHER.md` | - | licence texts of the npm packages inside the Ketcher bundle |
| ZIP-E2E | `docs/coda/prompt/ZIP-E2E.md` | - | browser test of a real .zip drop on the site |
| CI-PUSH-WAIT | `docs/coda/prompt/CI-PUSH-WAIT.md` | - | pre-push hook warns when the last run is still queued |
| CI-MERGE-MAIN-GUARD | `docs/coda/prompt/CI-MERGE-MAIN-GUARD.md` | - | fondi_main.py refuses without a real conflict |
| MCP-APP-ENTRY | `docs/coda/prompt/MCP-APP-ENTRY.md` | - | desktop app starts the MCP server (check main first) |
| BP4NTA-PAGE | `docs/coda/prompt/BP4NTA-PAGE.md` | - | BP4NTA sheet and PFAS levels in the site and app |
| APP-SETTINGS-PROBE | `docs/coda/prompt/APP-SETTINGS-PROBE.md` | - | find every panel option that is not remembered |
| SPEC-BG-SUBTRACT | `docs/coda/prompt/SPEC-BG-SUBTRACT.md` | - | Xcalibur study: spectrum minus averaged background spectrum of one or two RT ranges |
| SPEC-CHARGE-DECONV | `docs/coda/prompt/SPEC-CHARGE-DECONV.md` | - | Xcalibur study: one HR spectrum to isotope clusters with charge and neutral mass |
| DAD-PEAK-PURITY | `docs/coda/prompt/DAD-PEAK-PURITY.md` | - | Xcalibur study: UV peak purity across a DAD peak, numbers shown |
| VIEW-LAYOUT-FILE | `docs/coda/prompt/VIEW-LAYOUT-FILE.md` | - | Xcalibur study: save a panel layout and apply it to other files; CLI layout render |
| SPEC-AMPLIFY | `docs/coda/prompt/SPEC-AMPLIFY.md` | - | Xcalibur study: magnify one stretch of a spectrum or chromatogram (display only) |
| QUAN-CURVE-VIEW | `docs/coda/prompt/QUAN-CURVE-VIEW.md` | - | Xcalibur study: Quan-like calibration view in the site (owner yes 9 Dec, Flow stays hidden) |
| SLD-READ-CORE | `docs/coda/prompt/SLD-READ-CORE.md` | - | Thermo study: read the Xcalibur sequence `.sld` into a `sequence/1` document |
| METH-OPEN-FILE | `docs/coda/prompt/METH-OPEN-FILE.md` | - | Thermo study: open a standalone `.meth` through the `.raw` method decoder |
| PRIVACY-NOTICE | `docs/coda/prompt/PRIVACY-NOTICE.md` | - | privacy page names every host of `connect-src` (report form) and a contact; after PR 4438 |
| APP-NARROW-REAL-WINDOW | `docs/coda/prompt/APP-NARROW-REAL-WINDOW.md` | - | 500 px minimum and Snap Layouts in real Windows and macOS windows |
| APP-START-FRAMES-REAL | `docs/coda/prompt/APP-START-FRAMES-REAL.md` | - | frames of the start flash from the real windows |
| ITALIAN-SEARCH-KEYWORDS | `docs/coda/prompt/ITALIAN-SEARCH-KEYWORDS.md` | - | four search keyword keys still hold Italian words |
| ZIP-OLD-NOTICE | `docs/coda/prompt/ZIP-OLD-NOTICE.md` | - | remove or reword the old 'cannot open .zip' notice |
| INDEX-RANGES-PARALLEL | `docs/coda/prompt/INDEX-RANGES-PARALLEL.md` | - | Thermo open study: index of one large file built on every core over ranges of scans, same bytes |
| RAW-TRAILER-ONCE | `docs/coda/prompt/RAW-TRAILER-ONCE.md` | - | Thermo open study: Thermo scan table: read of the scan trailer, the rest of the table time after PR 4515 |
| APP-OPEN-ENTRY | `docs/coda/prompt/APP-OPEN-ENTRY.md` | - | Thermo open study: app: `lr_entry` takes 1.3 s on a large vendor sample after its index is built |
| SEQ-CARRYOVER | `docs/coda/prompt/SEQ-CARRYOVER.md` | - | cross-field ideas 3a: carry-over percent in the blanks after a loaded sample (owner yes 10 Dec) |
| TABLE-DIFF-RUNS | `docs/coda/prompt/TABLE-DIFF-RUNS.md` | - | cross-field ideas 2b: rows gained, lost, split, merged between two feature tables (owner yes 10 Dec) |
| MANINT-FOLLOW-SHAPE | `docs/coda/prompt/MANINT-FOLLOW-SHAPE.md` | - | cross-field ideas 1a: shape similarity of a followed manual window (owner yes 10 Dec) |
| MANINT-VS-AUTO | `docs/coda/prompt/MANINT-VS-AUTO.md` | - | cross-field ideas 1b: manual area next to the automatic one (owner yes 10 Dec) |
| MS2-RESIDUAL | `docs/coda/prompt/MS2-RESIDUAL.md` | - | cross-field ideas 4b: MS2 remainder after a reference spectrum is subtracted (owner yes 10 Dec) |
| FEEDBACK-TRIAGE | `docs/coda/prompt/FEEDBACK-TRIAGE.md` | - | daily sorting of bug and suggestion issues, verdicts and queue rows |
| SEARCH-ROUTE-CLI | `docs/coda/prompt/SEARCH-ROUTE-CLI.md` | - | search study 9 Dec: the search box answer as one route `search/1` + CLI |
| SEARCH-MS2-FRAGMENT | `docs/coda/prompt/SEARCH-MS2-FRAGMENT.md` | - | search study: MS2 scans by product ion or neutral loss |
| SEARCH-SCAN-FILE-JUMP | `docs/coda/prompt/SEARCH-SCAN-FILE-JUMP.md` | - | search study: `scan 1234`, file and sample names (UI) |
| SEARCH-SETTINGS-FIND | `docs/coda/prompt/SEARCH-SETTINGS-FIND.md` | - | search study: every setting found and changed (UI) |
| SEARCH-HELP-ANSWERS | `docs/coda/prompt/SEARCH-HELP-ANSWERS.md` | - | search study: «how do I…» finds help notes and tour steps (UI) |
| WIFF-SCAN-FAST | `docs/coda/prompt/WIFF-SCAN-FAST.md` | - | SCIEX audit 10 Dec: faster `.wiff.scan` decoding, same bytes (slowest reader per MB) |
| WIFF-PROBE-LIGHT | `docs/coda/prompt/WIFF-PROBE-LIGHT.md` | - | SCIEX audit 10 Dec: site probe reads heads only, not all of sample 0 |
| WIFF-WEB-EXTERNAL | `docs/coda/prompt/WIFF-WEB-EXTERNAL.md` | - | SCIEX audit 10 Dec: site reads every SCIEX `.wiff` as binary, no intermediate mzML in OPFS |
| WIFF-OLE-FAST | `docs/coda/prompt/WIFF-OLE-FAST.md` | - | SCIEX audit 10 Dec: OLE2 sector runs, indexed streams, one `method_no` |
| WIFF-SMRM-MEMORY | `docs/coda/prompt/WIFF-SMRM-MEMORY.md` | - | SCIEX audit 10 Dec: scheduled MRM keeps one time vector, not one per transition |
| DRAW-HIDDEN-LAYOUT | `docs/coda/prompt/DRAW-HIDDEN-LAYOUT.md` | - | start Ketcher from a hidden Draw page with a real size |
| TP-TEMPLATE-LEVELS | `docs/coda/prompt/TP-TEMPLATE-LEVELS.md` | - | TP study template and card: measured or fixed levels |
| ESTIMATE-HINT-MEASURED | `docs/coda/prompt/ESTIMATE-HINT-MEASURED.md` | - | features.estimate and its hint compare against measured levels |
| ITALIAN-RULE-KEYS | `docs/coda/prompt/ITALIAN-RULE-KEYS.md` | - | English keys origin and to_calibrate in the fragment-rule file |
| RAW-SCAN-EARLY-SITE-E2E | `docs/coda/prompt/RAW-SCAN-EARLY-SITE-E2E.md` | - | site browser test of the early scan before the index |
| ZIP-OPEN | `docs/coda/prompt/ZIP-OPEN.md` | - | open spectrometry files inside a .zip (site, app, CLI) |
| SEMIQUANT-STUDY | `docs/coda/prompt/SEMIQUANT-STUDY.md` | - | Gemini idea 4 (owner yes 9 Dec, after 1-3): standard-free semi-quantification, study |
| FORMULA-GRAMMAR | `docs/coda/prompt/FORMULA-GRAMMAR.md` | - | hydrates, isotopes, [2M+Na]+, [M+2H]2+ |
| JS-MASS-CLEANUP | `docs/coda/prompt/JS-MASS-CLEANUP.md` | - | no mass sums in JS |
| MARKS-TO-ROWS | `docs/coda/prompt/MARKS-TO-ROWS.md` | - | hand-marked map points become rows (UI) |
| TABLE-RT-GROUPS | `docs/coda/prompt/TABLE-RT-GROUPS.md` | - | rows of one RT under a group (UI) |
| SEARCH-MS2-FORMULA | `docs/coda/prompt/SEARCH-MS2-FORMULA.md` | - | search `frag C7H7+` and `nl CO2` read by the common reader |
| TEXT-READ-CLI | `docs/coda/prompt/TEXT-READ-CLI.md` | - | `ion read`: CLI route of the text reader |
| ISO-TABLE-XLSX | `docs/coda/prompt/ISO-TABLE-XLSX.md` | - | isotope comparison table as .xlsx |
| ISO-FIT-FIGURE | `docs/coda/prompt/ISO-FIT-FIGURE.md` | - | SVG figure of the isotope comparison |
| ISO-FIT-BATCH | `docs/coda/prompt/ISO-FIT-BATCH.md` | - | one formula over many spectra, table of scores |
| SEARCH-MASS-PAIR | `docs/coda/prompt/SEARCH-MASS-PAIR.md` | - | search study: two masses give Δ Da, ppm, resolving power |
| SEARCH-NAME-ADDUCT | `docs/coda/prompt/SEARCH-NAME-ADDUCT.md` | - | search study: `caffeine M+Na`, SMILES read as ions |
| SEARCH-CMD-ARGS | `docs/coda/prompt/SEARCH-CMD-ARGS.md` | - | search study: `xic 305.1 5 ppm`, `map 250-400` run directly |
| SEARCH-SERIES-MDF | `docs/coda/prompt/SEARCH-SERIES-MDF.md` | - | search study: CF2/CH2 series, KMD, mass-defect filter |
| SEARCH-UNIT-CONVERT | `docs/coda/prompt/SEARCH-UNIT-CONVERT.md` | - | search study: ng/mL to nM with the molar mass, dilutions |
| AI-FINDABLE | `docs/coda/prompt/AI-FINDABLE.md` | - | llms.txt, clear README, question page, monthly check of AI answers |
| ASTRAL-MZ-ORDER | `docs/coda/prompt/ASTRAL-MZ-ORDER.md` | - | public Astral TMT .raw: MS2 m/z out of order, mzML invalid (msconvert fine) |
| READ-PARTIAL-ALL | `docs/coda/prompt/READ-PARTIAL-ALL.md` | - | owner rule: cut or damaged files flagged and opened with what is readable, all readers |
| TOLERANCE-SWEEP | `docs/coda/prompt/TOLERANCE-SWEEP.md` | - | tolerance study: library files altered by hand, outcome per reader, silent changes flagged |
