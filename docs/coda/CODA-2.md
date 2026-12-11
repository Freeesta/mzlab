# Roadmap queue, part 2 (waiting rows)

Rows that cannot start yet: they wait on an owner decision, on the owner's Mac or on another row. `docs/coda/CODA.md` holds the free rows. Same columns, same checks, own 25,600 B cap. When a row becomes free (its `needs first` is `-`), move it to CODA.md in the queue PR.

| id | prompt file | needs first | notes |
|---|---|---|---|
| RAW-EVENT-LAYOUTS | `docs/coda/prompt/RAW-EVENT-LAYOUTS.md` | needs owner decision: run on the owner's Mac (public .raw of the Orbitrap study) or copy them to the data repo | decode Eclipse, LTQ Velos, LTQ XL event tables |
| RAW-SLOW-CONVERT | `docs/coda/prompt/RAW-SLOW-CONVERT.md` | needs owner decision: run on the owner's Mac (the slow Q Exactive Plus file) | one file converts in 26 s instead of 0.7 s |
| SEMIQUANT-ENGINE | `docs/coda/prompt/SEMIQUANT-ENGINE.md` | SEMIQUANT-STUDY | semi-quantification in the engine |
| SEMIQUANT-REPORT | `docs/coda/prompt/SEMIQUANT-REPORT.md` | SEMIQUANT-ENGINE | semi-quantified values shown with their interval |
| NORM-ISTD-WINDOWS | `docs/coda/prompt/NORM-ISTD-WINDOWS.md` | NORM-MULTI-ISTD | one standard per RT window |
| NORM-ISTD-CLI | `docs/coda/prompt/NORM-ISTD-CLI.md` | NORM-MULTI-ISTD | `table istd` proposal command (catalog room) |
| FIELD-COMPONENT | `docs/coda/prompt/FIELD-COMPONENT.md` | chat:COMMANDS-FUZZY | one combobox for the page (UI) |
| FIELDS-USE-READER | `docs/coda/prompt/FIELDS-USE-READER.md` | FIELD-COMPONENT | fields use the reader (UI) |
| FORMULA-READERS-ONE | `docs/coda/prompt/FORMULA-READERS-ONE.md` | FORMULA-GRAMMAR | one formula and adduct reader |
| TABLE-FILTER-ONE | `docs/coda/prompt/TABLE-FILTER-ONE.md` | FIELD-COMPONENT | one filter rule (UI) |
| COMMANDS-FUZZY-CLI | `docs/coda/prompt/COMMANDS-FUZZY-CLI.md` | chat:COMMANDS-FUZZY | CLI route of the fuzzy command search (catalog room) |
| ISO-OVERLAY-ONE | `docs/coda/prompt/ISO-OVERLAY-ONE.md` | ISO-MATCH-ENGINE | pattern over the spectrum: tight zoom, differences, LR and HR (UI) |
| ISO-OVERLAY-FORM | `docs/coda/prompt/ISO-OVERLAY-FORM.md` | ISO-OVERLAY-ONE | one form for the isotope pattern, LR too (UI) |
| PT-PATTERN-ON-SPECTRUM | `docs/coda/prompt/PT-PATTERN-ON-SPECTRUM.md` | ISO-OVERLAY-ONE | periodic table formula to the pattern on the spectrum (UI) |
| JOSS-PAPER-PREP | `docs/coda/prompt/JOSS-PAPER-PREP.md` | needs owner decision: start after the preprint and first lab users (JOSS from 6 Apr 2027) | draft paper.md and review checklist |
| PAPER-FIGURES | `docs/coda/prompt/PAPER-FIGURES.md` | WIFF-PWIZ-REPORT, QUANT-COMPARE | paper stage 5: one command rebuilds the figures |
| THERMO-IT-ISOLATION | `docs/coda/prompt/THERMO-IT-ISOLATION.md` | needs owner decision: run on the owner's Mac (a second public ion-trap .raw with msconvert reference) | isolation width of Thermo ion-trap MS2 |
| THERMO-FILTER-FLAGS | `docs/coda/prompt/THERMO-FILTER-FLAGS.md` | needs owner decision: run on the owner's Mac (public Orbitrap fixtures of the study) | the rewritten Thermo filter loses `w`, `sid=`, `cv=`, `lock`, `@ptr` |
| THERMO-SPS-PRECURSOR | `docs/coda/prompt/THERMO-SPS-PRECURSOR.md` | needs owner decision: run on the owner's Mac (public Orbitrap fixtures of the study) | SPS-MS3 lists its MS2 precursor as msconvert does, SPS ions kept as userParams |
| WIFF-HEADERS-REF-PUBLIC | `docs/coda/prompt/WIFF-HEADERS-REF-PUBLIC.md` | needs owner decision: run on the owner's Mac (public SCIEX IDA, PI, EPI files) | four open SCIEX header items of PR 4270 |
| COVERAGE-MORE-FILES | `docs/coda/prompt/COVERAGE-MORE-FILES.md` | needs owner decision: run on the owner's Mac (downloads from data sites) | public files for the gaps of the coverage table |
| THREADS-CORES-MEASURE | `docs/coda/prompt/THREADS-CORES-MEASURE.md` | needs owner decision: run on the owner's Mac (8+ cores) or a larger runner | measure the thread pools of PR 4249 |
| AGENT-BENCH-TASKS | `docs/coda/prompt/AGENT-BENCH-TASKS.md` | needs owner decision: not before March 2027 (owner 9 Dec) | tasks with known answers for AI agents (paper B) |
| CITATION-PREFERRED | `docs/coda/prompt/CITATION-PREFERRED.md` | needs owner decision: the DOI of the preprint (planned 15 Jan 2027) | `preferred-citation` in CITATION.cff |
| WINDOWS-SIGN-VERIFY | `docs/coda/prompt/WINDOWS-SIGN-VERIFY.md` | needs owner decision: after a Windows signing route is chosen and the first signing works | signature check in the Windows job |
| APP-SIGN-NOTARISE | `docs/coda/prompt/APP-SIGN-NOTARISE.md` | needs owner decision: Apple Developer account and notarisation credentials | sign the Mac app |
| APP-UPDATE-SKIP-WASM | `docs/coda/prompt/APP-UPDATE-SKIP-WASM.md` | APP-ENGINE-WASM-GAP | engine audit 3.1: the app's page update downloads every site module the native engine replaces |
| BROWSER-NOTICE-REAL | `docs/coda/prompt/BROWSER-NOTICE-REAL.md` | needs owner decision: a real Safari test on the owner's Mac | browser notice in real Safari and Firefox |
| ION-COUNTS-LABELS | `docs/coda/prompt/ION-COUNTS-LABELS.md` | needs owner decision: real-file facts (counts and format only) | fill time and Q1 scan facts of `raw xic --ions` |
| FILE-METHOD-FIELDS | `docs/coda/prompt/FILE-METHOD-FIELDS.md` | needs owner decision: format facts of the real `.wiff` method streams | fill time and Q1 resolution of `.wiff` |
| BIOTRANSFORMER-FORMAT | `docs/coda/prompt/BIOTRANSFORMER-FORMAT.md` | needs owner decision: header line of one real BioTransformer CSV | reader aliases against a real output |
| RAW-VERSIONS | `docs/coda/prompt/RAW-VERSIONS.md` | needs owner decision: version numbers of the owner's Thermo `.raw` files | Thermo versions beyond 57, 63, 64, 66 |
| EXAMPLES-TOUR | `docs/coda/prompt/EXAMPLES-TOUR.md` | needs owner decision: the owner confirms the quality of the new example data on the site | guided tour that follows the story of the examples (Full Scan, MS2, MRM, HRMS) |
| RAW-PRM-DIA-SWEEP | `docs/coda/prompt/RAW-PRM-DIA-SWEEP.md` | needs owner decision: run on the owner's Mac (Orbitrap fixtures) | PRM/DIA kinds on the Orbitrap files |
| CANVAS-SHARP-MAC | `docs/coda/prompt/CANVAS-SHARP-MAC.md` | needs owner decision: Mac on (real WKWebView) | chart text soft at normal zoom in the Mac app |
| XIC-BEFORE-INDEX-COLD | `docs/coda/prompt/XIC-BEFORE-INDEX-COLD.md` | needs owner decision: owner's Mac and a Windows PC | XIC-before-index timed on a cold external disk |
| HELP-CENTROID-DESC | `docs/coda/prompt/HELP-CENTROID-DESC.md` | needs owner decision: how a step description may change on purpose | `centroid` step text still says HR is never centroided |
| ISO-FIT-FROM-FILE | `docs/coda/prompt/ISO-FIT-FROM-FILE.md` | ISO-MATCH-ENGINE | `ion fit FILE --rt T` straight from a data file |
| ISO-FIT-SATURATION | `docs/coda/prompt/ISO-FIT-SATURATION.md` | ISO-MATCH-ENGINE | flag saturated sticks in the isotope fit |
| ISO-FIT-CHARGE-STATES | `docs/coda/prompt/ISO-FIT-CHARGE-STATES.md` | ISO-OVERLAY-ONE | isotope fit for element counts and charge |
| ISO-OVERLAY-PROFILE-UNIT | `docs/coda/prompt/ISO-OVERLAY-PROFILE-UNIT.md` | ISO-OVERLAY-ONE | theoretical profile line at unit resolution |
| ISO-FORM-LR-PALETTE | `docs/coda/prompt/ISO-FORM-LR-PALETTE.md` | ISO-OVERLAY-FORM | palette "Isotope simulation" at unit resolution |
| SEC-WEB-MANIFEST-SIGN | `docs/coda/prompt/SEC-WEB-MANIFEST-SIGN.md` | needs owner decision: reuse the updater signing key for the web-part manifest | security check 9 Dec: signed web-part manifest (S3) |
| APP-KEYS-ZOOM | `docs/coda/prompt/APP-KEYS-ZOOM.md` | needs owner decision: starts only after PR 4411 (zoom keys) is merged | zoom keys in the app key list once PR 4411 is in |
| DOCS-SIDE-PANEL | `docs/coda/prompt/DOCS-SIDE-PANEL.md` | needs owner decision: whether the documentation opens in a side panel | docs in a side panel inside the app |
| DOCS-UNHIDE | `docs/coda/prompt/DOCS-UNHIDE.md` | needs owner decision: the owner's yes to show the documentation links | turn the documentation links on |
| SLD-SURFACES | `docs/coda/prompt/SLD-SURFACES.md` | SLD-READ-CORE | Thermo study: show the sequence in site, app and CLI (`file sequence`), parity |
| USAGE-STATS | `docs/coda/prompt/USAGE-STATS.md` | needs owner decision: owner said not now (9 Dec 2026); recommended opt-in | anonymous usage timings sent only after the user's yes (study `USAGE_STATS_STUDY.md`) |
| USAGE-REPORT | `docs/coda/prompt/USAGE-REPORT.md` | USAGE-STATS | weekly table of slow steps, waits, repeats, errors from the usage data |
| RAW-OPEN-BENCH-VENDOR | `docs/coda/prompt/RAW-OPEN-BENCH-VENDOR.md` | needs owner decision: run on a Windows PC with FreeStyle or Xcalibur installed (the owner times the vendor programs by hand) | Thermo open study: measure mzLab against FreeStyle and Qual Browser on the same Windows PC and file |
| SEARCH-ROW-ACTIONS | `docs/coda/prompt/SEARCH-ROW-ACTIONS.md` | FIELD-COMPONENT | search study: actions per row, pinned searches (UI) |
| WIFF-TOF-READ | `docs/coda/prompt/WIFF-TOF-READ.md` | needs owner decision: run on the owner's Mac (a real TripleTOF/ZenoTOF `.wiff` with its msconvert mzML into the library) | SCIEX audit 10 Dec: read Q-TOF `.wiff` blocks (decoder exists, not called) |
| WIFF-PERIODS | `docs/coda/prompt/WIFF-PERIODS.md` | needs owner decision: run on the owner's Mac (a real multi-period `.wiff` with its msconvert mzML) | SCIEX audit 10 Dec: methods with several periods |
| LIB-WASM-UNDER-CAP | `docs/coda/prompt/LIB-WASM-UNDER-CAP.md` | needs owner decision: not before Monday 14 Dec 2026 (credits) | libraries .wasm back under 614,400 B (not before 14 Dec) |
| HR-WASM-UNDER-CAP | `docs/coda/prompt/HR-WASM-UNDER-CAP.md` | needs owner decision: not before Monday 14 Dec 2026 (credits) | hr .wasm back under 1,945,600 B (not before 14 Dec) |
| APP-RECENT-DOCK-JUMP | `docs/coda/prompt/APP-RECENT-DOCK-JUMP.md` | needs owner decision: a native-binding dependency in the desktop crate | recent files in the macOS Dock menu and Windows jump list |
| GNPS-RAW-CHECK | `docs/coda/prompt/GNPS-RAW-CHECK.md` | needs owner decision: run on the owner's Mac (download 7 public .raw from MassIVE) | Astral, Ascend and 2025 Thermo files that GNPS2 cannot read |
| LISTINGS-SUBMIT | `docs/coda/prompt/LISTINGS-SUBMIT.md` | needs owner decision: submissions use the owner's accounts | bio.tools, MS software lists, forum answer |
| LIB-PANEL-ENGINE | `docs/coda/prompt/LIB-PANEL-ENGINE.md` | chat:LIB-PANEL-B | library tab search and grouping through libset/libmatch/1, CLI route |
| LIB-ASSIGN | `docs/coda/prompt/LIB-ASSIGN.md` | chat:LIB-PANEL-B | assign a candidate with its level, also from a feature-table row |
| LIB-ANALOG-MODE | `docs/coda/prompt/LIB-ANALOG-MODE.md` | chat:LIB-PANEL-B | Exact / Analog switch, named mass shift |
| LIB-QUERY-CHECKS | `docs/coda/prompt/LIB-QUERY-CHECKS.md` | chat:LIB-PANEL-B | precursor purity and MS1 isotope badge |
| LIB-RT-HINT | `docs/coda/prompt/LIB-RT-HINT.md` | chat:LIB-PANEL-B | logP or ΔRT per candidate |
| LIB-MIRROR-TOOLS | `docs/coda/prompt/LIB-MIRROR-TOOLS.md` | chat:LIB-PANEL-B | loss labels, enlarge, export of the mirror |
| LIB-NO-HITS | `docs/coda/prompt/LIB-NO-HITS.md` | LIB-ANALOG-MODE | next steps when nothing is found |
| LIB-VERSION-SHOW | `docs/coda/prompt/LIB-VERSION-SHOW.md` | chat:LIB-PANEL-B | library version and SHA-256 in tooltip and result |
| LIB-MSN-PANEL | `docs/coda/prompt/LIB-MSN-PANEL.md` | chat:LIB-PANEL-B | MSn tree search from the tab |
| LIB-FRAG-SPECIFIC | `docs/coda/prompt/LIB-FRAG-SPECIFIC.md` | LIB-PANEL-ENGINE | specificity of matched fragments on the mirror |
| LIB-PEAK-MUTE | `docs/coda/prompt/LIB-PEAK-MUTE.md` | LIB-PANEL-ENGINE | mute a peak, scores again |
| LIB-ISOMER-COMPARE | `docs/coda/prompt/LIB-ISOMER-COMPARE.md` | LIB-PANEL-ENGINE | discriminating peaks of 2-3 close candidates |
| LIB-FRAG-ATOMS | `docs/coda/prompt/LIB-FRAG-ATOMS.md` | LIB-ASSIGN | peak to substructure on the 2D card |
| LIB-CE-ENVELOPE | `docs/coda/prompt/LIB-CE-ENVELOPE.md` | LIB-PANEL-ENGINE | min-max envelope over energies |
| LIB-RED-FLAGS | `docs/coda/prompt/LIB-RED-FLAGS.md` | LIB-ASSIGN | margin, in-source fragment, blank, adduct pills |
| LIB-TREND-SPARK | `docs/coda/prompt/LIB-TREND-SPARK.md` | LIB-ASSIGN | trend of the peak across samples |
| LIB-ALL-DOCK | `docs/coda/prompt/LIB-ALL-DOCK.md` | chat:LIB-PANEL-B | dock the identify-all table beside the chromatogram |
| LIB-ALL-INTENSITY | `docs/coda/prompt/LIB-ALL-INTENSITY.md` | chat:LIB-PANEL-B | MS1 intensity column |
| LIB-ALL-TRIAGE | `docs/coda/prompt/LIB-ALL-TRIAGE.md` | LIB-ASSIGN | search, filters and accept/reject keys |
| LIB-ALL-GROUP | `docs/coda/prompt/LIB-ALL-GROUP.md` | LIB-PANEL-ENGINE | fold rows of one compound across RT |
