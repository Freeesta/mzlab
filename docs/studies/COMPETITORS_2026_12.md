# Projects close to mzLab, and how AI assistants pick software (study, 11 Dec 2026)

Who else reads vendor LC-MS files without the vendors' libraries, runs in the browser, or covers both triple-quadrupole MRM and high-resolution screening. Sources: each project's own page, package index or paper, read on 11 Dec 2026 (links at the end). Claims about other projects are what their pages say; nothing here was run by us unless stated. Product names are trademarks of their owners and are used only to say what is compared.

## The projects

| project | who, when | where it runs | vendor files without vendor libraries | QqQ MRM | HRMS features | license |
|---|---|---|---|---|---|---|
| GNPS2 LCMS Dashboard | UCSD, live service | server; the browser shows results | no; public files are converted on the server when a dataset is ingested | XIC and SRM overlays | XIC, maps, MS2, overlays of feature tables | open source |
| mzView | Mount Sinai (IDSL.ME), v1 on Zenodo 6 Dec 2026 | browser (Web Workers, WebAssembly, WebGL), offline after first visit | Bruker timsTOF `.d` (TDF/TSF) only; mzML, imzML | not stated | XIC, MS2 filters, ion mobility maps, MALDI imaging, MSP library search | MIT (Zenodo field says CC-BY-4.0) |
| OpenMassSpec | Sigilweaver, Rust and Python crates, `opentfraw` 4.0.0 on 27 Nov 2026 | library, no viewer | yes: Thermo, Bruker TDF, Waters, Agilent; SCIEX and Shimadzu marked "in development" | no | no | Apache-2.0 |
| MIL-Q | single developer on GitHub (1 star) | desktop (PyQt6), macOS first | no: `.wiff` through SCIEX Clearcore2; other vendors through msconvert | review and batch quantitation (component table, internal standards, calibration) | XIC, spectra | MIT (Clearcore2 belongs to SCIEX) |
| LCMSpector | ETH Zurich and Oxford, PLoS Comput Biol, Dec 2025 | desktop | no: mzML only | listed as unsupported | targeted XIC with calibration curves | MIT |
| rtmsEcho | CRAN 0.2.4, Jan 2026 (Anal. Chem. 2025) | R | yes, but only SCIEX Echo MS (acoustic ejection) `.wiff` | yes, for Echo MS | no | GPL (>= 3) |
| MASSter | Zamboni lab, ETH Zurich, since 2025 | Python, no GUI | no: vendor files through .NET builds | no | feature detection (OpenMS), alignment, gap filling, mzTab-M | PolyForm Noncommercial |
| MSbrowser | R Shiny app | local R, view in a browser | no: mzML, mzXML, netCDF | no | xcms parameter tuning, TIC, XIC | open source |
| mzLab | this repository | browser (`.wasm` + OPFS), desktop app and CLI, same bytes | Thermo `.raw`, SCIEX `.wiff`/`.wiff.scan`, Agilent `.d`, Waters `.raw`, Bruker TDF/TSF, Shimadzu, ANDI netCDF (`docs/reader-coverage.md`) | integration, calibration, reports | features, alignment, TP search, MS2 | MIT |

## Who is ahead, and on what

**Thermo coverage and its proof: OpenMassSpec.** `opentfraw` 4.0.0 says it is tested on format versions 63, 64 and 66 over a public corpus of 291 PRIDE files, with Orbitrap Ascend, Astral, Eclipse, Fusion Lumos and Exploris 480 among them, and it publishes its own error counts (scan metadata wrong on 34 of 291 files). mzLab's Thermo reader is a modified copy of `opentfraw` 2.0.0; it accepts versions 57, 63, 64 and 66, but the reference library has no Astral or Ascend file, so "mzLab reads Astral" is untested. Upstream and our copy differ by about 10,000 lines (see `vendor/opentfraw/MODIFICHE-MZLAB.md`). The row GNPS-RAW-CHECK gets the files.

**Ion mobility and imaging in the browser: mzView.** It opens timsTOF data and MALDI imaging (imzML) in the browser with no install, the same privacy promise as mzLab (data stay on the computer). It does not read Thermo or SCIEX files and says nothing about MRM. It is three weeks old and comes from a metabolomics group with users; expect it to grow fast.

**Public data without downloading: GNPS2 Dashboard.** Any file in MassIVE, PRIDE, MetaboLights, Zenodo or NORMAN opens from its USI. mzLab works only on files the user has. GNPS2 converts on its server, and its own example page marks four recent Thermo files (Orbitrap Ascend, a 2025 Q Exactive, an "Exploris 240" whose dataset metadata say Q Exactive, an Astral) as "no spectra". If mzLab reads them, that is a concrete point in its favour, and those files would join the reference library.

**Untargeted studies at scale: MASSter, MZmine.** Many-sample alignment and gap filling with established algorithms. mzLab has feature tables but no published benchmark yet (`mzlab-dati` holds the pre-registered plan).

**Where mzLab is ahead.** SCIEX `.wiff` with MRM read without SCIEX code and checked against msconvert: MIL-Q uses SCIEX's library, OpenSXRaw states its m/z are not reliable, rtmsEcho covers only Echo MS. One engine for browser, desktop and CLI with byte-for-byte parity, and a CLI made for AI agents. QqQ quantitation and HRMS screening in the same program. None of the projects above has all three.

## The GNPS2 example files

The dashboard's example page (11 Dec 2026) lists about 30 files. From the cloud container MassIVE, PRIDE, Zenodo, MetaboLights and the dashboard itself are blocked by the network policy; the page was read in the owner's browser.

| example | format | can mzLab open it |
|---|---|---|
| most examples (Q Exactive, Lumos, MS3 DDA, Astral DIA, timsTOF MS2, Bruker maXis/impact/micrOTOF, Waters, Sciex EMS-EPI and SWATH, GNPS task, MetaboLights, PRIDE, Zenodo, NORMAN) | mzML or mzXML, already converted | yes, by format; these exact files not tried |
| GC-MS (MTBLS105) | ANDI netCDF `.CDF` | yes, by format (three MetaboLights netCDF files pass in `docs/reader-coverage.md`) |
| Exploris 480 `.raw`, Q Exactive `.raw` converted at ingest | Thermo `.raw` | the same instrument families pass in the reference library |
| Orbitrap Astral `.raw` (works at GNPS2), Astral DDA 880 MB | Thermo `.raw`, Astral | untested; version 66 is accepted |
| Orbitrap Ascend, Exploris 240, Q Exactive 2025, Astral status-only (all "no spectra" at GNPS2) | Thermo `.raw` | untested; this is the interesting set |

Use as test files: yes for the seven `.raw` files (MassIVE accessions MSV000097196, MSV000101817, MSV000101358, MSV000101671, MSV000097281, MSV000101852, MSV000096674), once each dataset's license is checked (the library accepts only CC0, CC-BY and CC-BY-SA). The mzML/mzXML examples add little: they test other people's converters, not our readers.

### Result of GNPS-RAW-CHECK (11 Dec 2026, owner's Mac)
All seven files are format version 66. Three of the four "no spectra" files are cut deposits on MassIVE (2 to 15 MB where the header needs 72 to 102 MB), and the Ascend file is an unfinished run whose header declares zero scans; msconvert fails or writes no spectra on all four. mzLab refuses them with a clear error, and on the cut Astral file it recovers the intact MS1 scans with a warning. So mzLab does not read anything GNPS2 cannot; the "no spectra" label there is about the files. Astral DIA and Exploris 480 open and match msconvert on every spectrum (only the declared centroid/profile label differs). The Astral DDA TMT file with FAIMS fails: an MS2 Astral scan has m/z out of order and the mzML check rejects it (row ASTRAL-MZ-ORDER). The MassIVE datasets use its default CC0 license.

## How AI assistants come to recommend a program

An assistant names a program from two places. The first is its training data: text up to the model's cutoff, where a program counts if many independent pages mention it next to the task (papers, forum answers, lists, course pages). A project born in late 2026 is absent from most current models and enters the next ones only through what is written about it now. The second is a live web search during the conversation: the assistant searches, reads a few pages and repeats what they say. There, ranking and clear pages matter.

A December 2025 study of 112 Product Hunt products (Sharma, arXiv 2601.00912) found that assistants recognise a product when asked by name (94-99%) but rarely recommend it in a category question (3-8%). For the search-based assistant, visibility followed the number of other sites linking to the product and its community presence; page-side tricks ("GEO" scores) showed no effect. So the work is outside the repository more than inside it.

Actions for mzLab, in order of effect:
1. **Be cited.** The preprint (ChemRxiv, January 2027) and the JOSS paper are the strongest signal for scientific questions; every talk, poster and thesis that uses mzLab should cite the DOI.
2. **Be listed where people and crawlers look**: bio.tools (`docs/biotools.json` is ready), Zenodo (done), Wikipedia's list of mass spectrometry software (only through an independent editor, no self-written entry), the community lists of MS software on GitHub, the ms-utils.org list. Row LISTINGS-SUBMIT.
3. **Answer real questions in public**: Stack Exchange, the GNPS and MZmine forums, Reddit r/massspectrometry, when someone asks how to open a `.wiff` or `.raw` without the vendor software. One honest answer with a link per question, no spam.
4. **Make the pages easy to quote**: a README first paragraph that says what mzLab reads and does in one sentence each, a comparison table with sources, `llms.txt` at the site root, and a page that answers "open a Thermo .raw / SCIEX .wiff in the browser" in plain words. Row AI-FINDABLE.
5. **Measure**: ask the same five category questions to three assistants once a month and log whether mzLab is named (part of AI-FINDABLE).

## Sources
- GNPS2 LCMS Dashboard: https://dashboard.gnps2.org/ ; documentation https://ccms-ucsd.github.io/GNPSDocumentation/lcms-dashboard
- mzView: https://www.mzview.org/ ; Zenodo https://zenodo.org/records/24887591
- OpenMassSpec: https://github.com/Sigilweaver/OpenMassSpec ; https://sigilweaver.app/ ; `opentfraw` https://pypi.org/project/opentfraw/
- MIL-Q: https://github.com/pedronobrez/mil-q
- LCMSpector: https://pmc.ncbi.nlm.nih.gov/articles/PMC12725707/
- rtmsEcho: https://cran.r-project.org/web/packages/rtmsEcho/index.html
- MASSter: https://pypi.org/project/masster-light/
- MSbrowser: https://tkimhofer.github.io/msbrowser/
- Sharma, "The Discovery Gap: LLM Discoverability of Product Hunt Startups": https://arxiv.org/abs/2601.00912
