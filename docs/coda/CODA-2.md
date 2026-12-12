# Roadmap queue, part 2 (waiting rows)

Rows that cannot start yet: they wait on an owner decision, on the owner's Mac or on another row. `docs/coda/CODA.md` holds the free rows. Same columns, same checks, own 25,600 B cap. When a row becomes free (its `needs first` is `-`), move it to CODA.md in the queue PR.

| id | prompt file | needs first | notes |
|---|---|---|---|
| RAW-EVENT-LAYOUTS | `docs/coda/prompt/RAW-EVENT-LAYOUTS.md` | needs owner decision: run on the owner's Mac (public .raw of the Orbitrap study) or copy them to the data repo | A · decode Eclipse, LTQ Velos, LTQ XL event tables |
| RAW-SLOW-CONVERT | `docs/coda/prompt/RAW-SLOW-CONVERT.md` | needs owner decision: run on the owner's Mac (the slow Q Exactive Plus file) | A · one file converts in 26 s instead of 0.7 s |
| THERMO-IT-ISOLATION | `docs/coda/prompt/THERMO-IT-ISOLATION.md` | needs owner decision: run on the owner's Mac (a second public ion-trap .raw with msconvert reference) | A · isolation width of Thermo ion-trap MS2 |
| WIFF-HEADERS-REF-PUBLIC | `docs/coda/prompt/WIFF-HEADERS-REF-PUBLIC.md` | needs owner decision: run on the owner's Mac (public SCIEX IDA, PI, EPI files) | A · four open SCIEX header items of PR 4270 |
| RAW-VERSIONS | `docs/coda/prompt/RAW-VERSIONS.md` | needs owner decision: version numbers of the owner's Thermo `.raw` files | A · Thermo versions beyond 57, 63, 64, 66 |
| RAW-PRM-DIA-SWEEP | `docs/coda/prompt/RAW-PRM-DIA-SWEEP.md` | needs owner decision: run on the owner's Mac (Orbitrap fixtures) | A · PRM/DIA kinds on the Orbitrap files |
| WIFF-TOF-READ | `docs/coda/prompt/WIFF-TOF-READ.md` | needs owner decision: run on the owner's Mac (a real TripleTOF/ZenoTOF `.wiff` with its msconvert mzML into the library) | A · SCIEX audit 10 Dec: read Q-TOF `.wiff` blocks (decoder exists, not called) |
| WIFF-PERIODS | `docs/coda/prompt/WIFF-PERIODS.md` | needs owner decision: run on the owner's Mac (a real multi-period `.wiff` with its msconvert mzML) | A · SCIEX audit 10 Dec: methods with several periods |
| FILE-METHOD-FIELDS | `docs/coda/prompt/FILE-METHOD-FIELDS.md` | needs owner decision: format facts of the real `.wiff` method streams | A · fill time and Q1 resolution of `.wiff` |
| ION-COUNTS-LABELS | `docs/coda/prompt/ION-COUNTS-LABELS.md` | needs owner decision: real-file facts (counts and format only) | A · fill time and Q1 scan facts of `raw xic --ions` |
| BIOTRANSFORMER-FORMAT | `docs/coda/prompt/BIOTRANSFORMER-FORMAT.md` | needs owner decision: header line of one real BioTransformer CSV | A · reader aliases against a real output |
| COVERAGE-MORE-FILES | `docs/coda/prompt/COVERAGE-MORE-FILES.md` | needs owner decision: run on the owner's Mac (downloads from data sites) | A · public files for the gaps of the coverage table |
| WATERS-FUNC-NAME | `docs/coda/prompt/WATERS-FUNC-NAME.md` | chat:PR-4663 | A · Waters function names in the file list; starts after PR 4663 merges |
| SLD-SURFACES | `docs/coda/prompt/SLD-SURFACES.md` | SLD-READ-CORE | A · Thermo study: show the sequence in site, app and CLI (`file sequence`), parity |
| APP-UPDATE-SKIP-WASM | `docs/coda/prompt/APP-UPDATE-SKIP-WASM.md` | APP-ENGINE-WASM-GAP | B · engine audit 3.1: the app's page update downloads every site module the native engine replaces |
| XIC-BEFORE-INDEX-COLD | `docs/coda/prompt/XIC-BEFORE-INDEX-COLD.md` | needs owner decision: owner's Mac and a Windows PC | C · XIC-before-index timed on a cold external disk |
| RAW-OPEN-BENCH-VENDOR | `docs/coda/prompt/RAW-OPEN-BENCH-VENDOR.md` | needs owner decision: run on a Windows PC with FreeStyle or Xcalibur installed (the owner times the vendor programs by hand) | C · Thermo open study: measure mzLab against FreeStyle and Qual Browser on the same Windows PC and file |
| THREADS-CORES-MEASURE | `docs/coda/prompt/THREADS-CORES-MEASURE.md` | needs owner decision: run on the owner's Mac (8+ cores) or a larger runner | C · measure the thread pools of PR 4249 |
| FIELD-COMPONENT | `docs/coda/prompt/FIELD-COMPONENT.md` | chat:COMMANDS-FUZZY | E · one combobox for the page (UI) |
| FIELDS-USE-READER | `docs/coda/prompt/FIELDS-USE-READER.md` | FIELD-COMPONENT | E · fields use the reader (UI) |
| FORMULA-READERS-ONE | `docs/coda/prompt/FORMULA-READERS-ONE.md` | FORMULA-GRAMMAR | E · one formula and adduct reader |
| TABLE-FILTER-ONE | `docs/coda/prompt/TABLE-FILTER-ONE.md` | FIELD-COMPONENT | E · one filter rule (UI) |
| COMMANDS-FUZZY-CLI | `docs/coda/prompt/COMMANDS-FUZZY-CLI.md` | chat:COMMANDS-FUZZY | E · CLI route of the fuzzy command search (catalog room) |
| SEARCH-ROW-ACTIONS | `docs/coda/prompt/SEARCH-ROW-ACTIONS.md` | FIELD-COMPONENT | E · search study: actions per row, pinned searches (UI) |
| SEMIQUANT-ENGINE | `docs/coda/prompt/SEMIQUANT-ENGINE.md` | SEMIQUANT-STUDY | F · semi-quantification in the engine |
| SEMIQUANT-REPORT | `docs/coda/prompt/SEMIQUANT-REPORT.md` | SEMIQUANT-ENGINE | F · semi-quantified values shown with their interval |
| HELP-CENTROID-DESC | `docs/coda/prompt/HELP-CENTROID-DESC.md` | needs owner decision: how a step description may change on purpose | F · `centroid` step text still says HR is never centroided |
| LIB-PACK-CHECK | `docs/coda/prompt/LIB-PACK-CHECK.md` | chat:PR-4683 | F · real MSnLib/GNPS package sizes after the first Pages build with them; after PR 4683 merges |
| LIB-WASM-UNDER-CAP | `docs/coda/prompt/LIB-WASM-UNDER-CAP.md` | needs owner decision: not before Monday 14 Dec 2026 (credits) | F · libraries .wasm back under 614,400 B (not before 14 Dec) |
| HR-WASM-UNDER-CAP | `docs/coda/prompt/HR-WASM-UNDER-CAP.md` | needs owner decision: not before Monday 14 Dec 2026 (credits) | F · hr .wasm back under 1,945,600 B (not before 14 Dec) |
| MAP-CASCADE-FIGURE | `docs/coda/prompt/MAP-CASCADE-FIGURE.md` | MAP-CASCADE | G · `trace cascade --figure`: ridgeline as SVG/PNG from the CLI, drawing moved to Rust |
| APP-KEYS-ZOOM | `docs/coda/prompt/APP-KEYS-ZOOM.md` | APP-KEYS-HELP | I · zoom keys in the app key list once PR 4411 is in |
| APP-RECENT-DOCK-JUMP | `docs/coda/prompt/APP-RECENT-DOCK-JUMP.md` | needs owner decision: a native-binding dependency in the desktop crate | I · recent files in the macOS Dock menu and Windows jump list |
| CANVAS-SHARP-MAC | `docs/coda/prompt/CANVAS-SHARP-MAC.md` | needs owner decision: Mac on (real WKWebView) | I · chart text soft at normal zoom in the Mac app |
| APP-SIGN-NOTARISE | `docs/coda/prompt/APP-SIGN-NOTARISE.md` | needs owner decision: Apple Developer account and notarisation credentials | I · sign the Mac app |
| WINDOWS-SIGN-VERIFY | `docs/coda/prompt/WINDOWS-SIGN-VERIFY.md` | needs owner decision: after a Windows signing route is chosen and the first signing works | I · signature check in the Windows job |
| BROWSER-NOTICE-REAL | `docs/coda/prompt/BROWSER-NOTICE-REAL.md` | needs owner decision: a real Safari test on the owner's Mac | I · browser notice in real Safari and Firefox |
| SEC-WEB-MANIFEST-SIGN | `docs/coda/prompt/SEC-WEB-MANIFEST-SIGN.md` | needs owner decision: reuse the updater signing key for the web-part manifest | K · security check 9 Dec: signed web-part manifest (S3) |
| USAGE-STATS | `docs/coda/prompt/USAGE-STATS.md` | needs owner decision: owner said not now (9 Dec 2026); recommended opt-in | K · anonymous usage timings sent only after the user's yes (study `USAGE_STATS_STUDY.md`) |
| USAGE-REPORT | `docs/coda/prompt/USAGE-REPORT.md` | USAGE-STATS | K · weekly table of slow steps, waits, repeats, errors from the usage data |
| RELEASE-WEEKLY | `docs/coda/prompt/RELEASE-WEEKLY.md` | needs owner decision: releases are published by Claude each night (owner 9 Dec); automate them or drop the row | K · automatic release; owner 8 Dec: daily for now, cadence as a parameter |
| EXAMPLES-TOUR | `docs/coda/prompt/EXAMPLES-TOUR.md` | needs owner decision: the owner confirms the quality of the new example data on the site | L · guided tour that follows the story of the examples (Full Scan, MS2, MRM, HRMS) |
| DOCS-SIDE-PANEL | `docs/coda/prompt/DOCS-SIDE-PANEL.md` | needs owner decision: whether the documentation opens in a side panel | L · docs in a side panel inside the app |
| DOCS-UNHIDE | `docs/coda/prompt/DOCS-UNHIDE.md` | needs owner decision: the owner's yes to show the documentation links | L · turn the documentation links on |
| JOSS-PAPER-PREP | `docs/coda/prompt/JOSS-PAPER-PREP.md` | needs owner decision: start after the preprint and first lab users (JOSS from 6 Apr 2027) | M · draft paper.md and review checklist |
| PAPER-FIGURES | `docs/coda/prompt/PAPER-FIGURES.md` | WIFF-PWIZ-REPORT, QUANT-COMPARE | M · paper stage 5: one command rebuilds the figures |
| AGENT-BENCH-TASKS | `docs/coda/prompt/AGENT-BENCH-TASKS.md` | needs owner decision: not before March 2027 (owner 9 Dec) | M · tasks with known answers for AI agents (paper B) |
| CITATION-PREFERRED | `docs/coda/prompt/CITATION-PREFERRED.md` | needs owner decision: the DOI of the preprint (planned 15 Jan 2027) | M · `preferred-citation` in CITATION.cff |
| LISTINGS-SUBMIT | `docs/coda/prompt/LISTINGS-SUBMIT.md` | needs owner decision: submissions use the owner's accounts | M · bio.tools, MS software lists, forum answer |
| DOI-ORCID-FILL | `docs/coda/prompt/DOI-ORCID-FILL.md` | needs owner decision: after the Zenodo release gives the DOI and the ORCID is chosen | M · fill `DOI` in `cite.rs` and `doi`/`orcid` in `CITATION.cff` |
| RAW-VERSION-NEAREST | `docs/coda/prompt/RAW-VERSION-NEAREST.md` | READ-PARTIAL-ALL | tolerance study: Thermo .raw of an unknown version read with the nearest layout, checked |
| VERSION-NEAREST-OTHERS | `docs/coda/prompt/VERSION-NEAREST-OTHERS.md` | RAW-VERSION-NEAREST | tolerance study: SCIEX block version, Agilent field type, Bruker compression |
| SILENT-DAMAGE-CHECKS | `docs/coda/prompt/SILENT-DAMAGE-CHECKS.md` | READ-REPORT-ONE | tolerance study: junk in Thermo trailers changes scan headers with no warning; mzML checksum |
| MZML-XML-RESYNC | `docs/coda/prompt/MZML-XML-RESYNC.md` | READ-PARTIAL-ALL | tolerance study: one broken XML element refuses a whole mzML |
| READ-REPORT-ONE | `docs/coda/prompt/READ-REPORT-ONE.md` | READ-PARTIAL-ALL | tolerance study: one read report in site, app, CLI, with "Donate this file" |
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
| LIB-ALL-TRIAGE | `docs/coda/prompt/LIB-ALL-TRIAGE.md` | LIB-ASSIGN | search, filters and accept/reject keys |
| LIB-ALL-GROUP | `docs/coda/prompt/LIB-ALL-GROUP.md` | LIB-PANEL-ENGINE | fold rows of one compound across RT |
