# mzLab

mzLab is free LC-MS analysis software. It runs in the web browser and as a desktop and command-line app, and your files stay on your computer. It reads mzML, Thermo `.raw`, SCIEX `.wiff`/`.wiff.scan`, Agilent `.D`, Waters, Shimadzu and Bruker files directly; what was tried for each format is in [`docs/reader-coverage.md`](docs/reader-coverage.md). It integrates triple-quadrupole (MRM) peaks and builds calibration curves, and it screens high-resolution data without a target list (feature tables, transformation products), with reproducible reports. The program shows the evidence (scores, errors, parameters), logs every automatic choice and leaves the decision to the user. Common questions: [`docs/questions.md`](docs/questions.md).

## Use

Downloads (desktop app, command line): [`DOWNLOAD.md`](DOWNLOAD.md).

Open https://mzcommons.github.io/mzlab/ in a recent browser (Chrome, Edge, Firefox, Safari) on a computer or tablet. Nothing to install: the calculation runs inside the browser. The first time about 10-15 MB are downloaded; after that it also works without internet and it can be installed as an app (Chrome/Edge: «Install» in the address bar; Safari: Add to Dock or to the Home screen).

- The desktop app built from the newest `main` (Mac, Windows, Linux; unsigned, not a release) is at <https://github.com/mzCommons/mzlab/releases/tag/app-prebuilt>; [`docs/download-app.md`](docs/download-app.md) explains how to open it on a Mac.
- Your files never leave your computer: the page sends them to no server and collects no visitor data (GitHub, which hosts the site, keeps its own request logs: [`docs/users/privacy.md`](docs/users/privacy.md)). Session, drawings and progress stay in the browser's storage and are restored when you reopen the page (same computer, same browser).
- Drag the `.mzML` files (and, if you like, the method `.dam`) onto any part of the window, or use «Load more files»; check times and types in the file table. With no files: «Try example files».
- Thermo `.raw`, SCIEX `.wiff` (with its `.wiff.scan`) and Agilent `.D` folders also open directly, in the site and in the desktop app. Waters (`.raw` folders), Shimadzu (`.qgd`/`.lcd`) and Bruker (`.d` timsTOF/TSF folders) files are read by dedicated native Rust reader modules (`crates/mzlab-lettori/`), fetched on demand in the browser or built into the desktop app. Reading a file is not yet proof that every number is right: which instruments and acquisitions were tried on public files, and which were compared with an independent converter, is in [`docs/reader-coverage.md`](docs/reader-coverage.md). Most have been opened but not yet compared; check your own results against the instrument software. What has an independent check, function by function, is on one page: [`docs/users/validation.md`](docs/users/validation.md).
- AI agents and scripts: every function is also in the command line, `mzlab-cli` (`--json` output, stable exit codes). `mzlab-cli mcp` serves the same commands as MCP tools for Claude Desktop and other assistants without a shell ([`docs/agenti/mcp.md`](docs/agenti/mcp.md)); no app is needed: [use mzLab from Claude in 5 minutes](docs/use-with-claude.md). Reproducible multi-step plans (Flow) run from the command line; the site's interface does not show them for now.
- New to MRM quantification? A [15-minute tutorial](docs/users/tutorial-mrm.md) walks through it on the example files, in the browser and from the command line.
- Work in a QTRAP lab? A [30-minute trial](docs/users/trial.md) and a report form help us find what does not work yet.
- Questions and ideas: [GitHub Discussions](https://github.com/mzCommons/mzlab/discussions). A file mzLab cannot read: [offer it](docs/users/send-files.md) so the next version can. Bugs: [issues](https://github.com/mzCommons/mzlab/issues/new/choose).
- On a smartphone, use a computer or tablet for Data and Draw instead. The interface is English only.

## The tabs

- Data: chromatograms (TIC, BPC, XIC, MRM), spectra, RT×m/z map, separate Full Scan / MS2 / MRM tabs, high-resolution files (Orbitrap, Q-TOF) and DDA; peak integration with a table exportable to Excel (.xlsx), background correction, m/z calculator, periodic table, adducts, neutral losses, comparison of MS2 with spectral libraries.
- Draw: Ketcher chemical editor for molecules, fragments and transformation pathways, with formula and mass under each structure and Δm above each arrow; the visible tools are chosen in «Editor tools»; export to PNG, JPEG, SVG and .ket.
- The «i» at the top opens the information.

With unit resolution an m/z is a candidate, not an identification.

## Similar projects

Facts from each project's own page, paper or package index, read on 11 Dec 2026 (details and sources: [`docs/studies/COMPETITORS_2026_12.md`](docs/studies/COMPETITORS_2026_12.md)). Pages change; check the link.

| Project | What it is | Runs in | Vendor files |
|---|---|---|---|
| [GNPS2 LCMS Dashboard](https://dashboard.gnps2.org/) | Viewer for public datasets (UCSD) | A server; the browser shows the results | Converted on the server when a dataset is ingested |
| [mzView](https://www.mzview.org/) | Viewer with ion mobility and MALDI imaging (Mount Sinai) | The browser, offline after the first visit | Bruker timsTOF `.d`; also mzML and imzML |
| [OpenMassSpec](https://github.com/Sigilweaver/OpenMassSpec) | Reader libraries in Rust and Python, no viewer | A library | Thermo, Bruker TDF, Waters, Agilent; SCIEX and Shimadzu listed as in development |
| [MIL-Q](https://github.com/pedronobrez/mil-q) | Quantitation review and batch processing (one developer) | Desktop (PyQt6), macOS first | `.wiff` through SCIEX's Clearcore2 library; other vendors through msconvert |
| [LCMSpector](https://pmc.ncbi.nlm.nih.gov/articles/PMC12725707/) | Targeted XIC with calibration curves (ETH Zurich, Oxford) | Desktop | mzML only |
| [rtmsEcho](https://cran.r-project.org/web/packages/rtmsEcho/index.html) | R package for SCIEX Echo MS data | R | SCIEX Echo MS `.wiff` only |
| [MASSter](https://pypi.org/project/masster-light/) | Feature detection and alignment, no GUI (Zamboni lab) | Python | Through .NET builds |
| [MSbrowser](https://tkimhofer.github.io/msbrowser/) | xcms parameter tuning, TIC and XIC | Local R, viewed in a browser | mzML, mzXML, netCDF |
| mzLab | This project | Browser, desktop app and command line | See [`docs/reader-coverage.md`](docs/reader-coverage.md) |

## Development

Everything needed by whoever modifies the program (rules, architecture, tests, decisions taken) is in [`AGENTS.md`](AGENTS.md) (core) and in [`docs/agenti/`](docs/agenti/) (one file per area). Using the static site or running the tests needs no compilation (classic JavaScript and ES modules, Python for the test suite). The Rust engine (`crates/`) is compiled to WebAssembly for the web and to a native binary for the desktop version and the parity tests. `python3 tools/verifica.py` runs all the checks (JS syntax, pytest, browser tests with Playwright); the site is built with `python3 tools/build_site.py` and is published automatically on every push to `main`.

## Use of artificial intelligence

The code, the tests and the technical documentation are developed with the assistance of generative AI tools (Claude Code, Anthropic), directed by the author; commits written with that assistance list it as co-author. What enters `main` is decided by the maintainer, and only after the mandatory automated tests. The program has an optional assistant (`crates/mzlab-llm`). It is opt-in and off by default: nothing runs and no request is sent unless you turn it on in Settings and give consent. All the calculation happens in the browser (or in the desktop app) with the rules written in the code.

## Licences and credits

The code is under the MIT licence (`LICENSE`). Third-party material, each with its own licence (texts in [`THIRD-PARTY-LICENSES.md`](THIRD-PARTY-LICENSES.md), also copied into the site):

- Ketcher 3.18.0 (EPAM Systems), Apache-2.0: `mzlab/web/vendor/ketcher/`, https://github.com/epam/ketcher
- OpenChemLib JS 9.25.1 (Zakodium / Actelion), BSD-3-Clause: `mzlab/web/vendor/openchemlib.js`, https://github.com/cheminfo/openchemlib-js
- Example files (`mzlab/web/esempi/`): laboratory example files of the project, CC0 1.0; the GC example `GC-EI.mzML` is a cut of Zenodo record 10.5281/zenodo.8312045, CC BY 4.0 (see `THIRD-PARTY-LICENSES.md`). The HRMS pair are cuts of the author's own series (full series: Zenodo 10.5281/zenodo.22798554).
- Element masses and abundances (`elements.js`): masses from OpenChemLib, atomic weights from Ketcher, IUPAC abundances.

## How to cite

Tool and AI-agent users: `mzlab-cli --version` and `--help` print the same citation reminder.

If you use mzLab in a publication or a report, cite the software with the data of [`CITATION.cff`](CITATION.cff) (GitHub's «Cite this repository» button formats it):

> Cristaudo, F., Calza, P., Fabbri, D. *mzLab: an open-source platform for mass spectrometry data analysis*. https://mzcommons.github.io/mzlab/ (code: https://github.com/mzCommons/mzlab, MIT licence). DOI: [10.5281/zenodo.24946752](https://doi.org/10.5281/zenodo.24946752) (concept DOI, all versions; version 1.0.0: [10.5281/zenodo.24946753](https://doi.org/10.5281/zenodo.24946753)).

## Known limits

- Not yet validated against the instrument software on several compounds.
- MS-Numpress compression in mzML is supported through the open-formats module (`crates/mzlab-lettori/`).
- Tested thoroughly with Chromium; Firefox and Safari only with the essential automated tests.

## Intended use, warranty and trademarks

mzLab is research and teaching software, provided as is without warranty (MIT licence); it is not a medical device and not meant for diagnostic or clinical decisions. It is independent and not affiliated with or endorsed by any instrument maker or software company; product and company names are trademarks of their owners, used only to say which files and programs mzLab works with. Readers contain no vendor code or library. Details: [`LEGAL.md`](LEGAL.md).
