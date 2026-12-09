# Changelog

Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions: [SemVer](https://semver.org/) `MAJOR.MINOR.PATCH` (the first release is 1.0.0). Written in English only: the section of a tag becomes the text of its GitHub release (`tools/versione.py --note`, `tools/note_release.py`). Sections: Added / Changed / Fixed.

Before putting the tag `vX.Y.Z`: move the entries of «Unreleased» below into the section `## [X.Y.Z] - YYYY-MM-DD`, bring the same version into `Cargo.toml`, `crates/mzlab-desktop/tauri.conf.json` and `CITATION.cff` (`python3 tools/versione.py --tag vX.Y.Z` checks it), then see `docs/agenti/release.md`.

## [Unreleased]

## [1.0.2] - 2026-12-09

New look, search and command-line features, and many reader and writer fixes since 1.0.1.

### Added
- Sage is the default tint in the site and the app (whoever saved settings keeps what they had).
- Light theme «Luce» by default, with soft tints in Settings (Daylight, Paper, Sage, Lavender); light mode follows fixed rules and has no setting. The header is like a side bar app, with a fixed panels button, and Drawing panels sit on the left.
- Search box: jump to an m/z or a retention time, extract the ions of a formula, show the isotope pattern and the PubChem and BioTransformer rows under a formula, and one tolerant name search over the molecules and the contaminant lists.
- Desktop app: a lasting «New version available» chip, and updates download in the background. The site has a visible Download button.
- `mzlab-cli mcp`: a stdio MCP server over the command line for Claude Desktop; the desktop app is also the CLI and MCP server (`mzlab cli ...`). The app and the CLI can share one index store (`--cache app`).
- Map: feature-table rows as markers, linked both ways with the table. QC RSD columns on every feature row. `estimate --optimize` scores a grid of parameter variants; `flow record --decisions` records the decisions and who made them.
- MRM ion ratios: tolerance by relative intensity (EU 2021/808) beside the fixed 30 %. Measured noise floor and minimum height are the defaults at unit resolution.
- Thermo `.raw` to mzML: serial number, Xcalibur version, source and detectors in the header, and a PSI-MS term for every instrument model the reader names. FT-ICR analyzers are read as high resolution. The Method window shows the file and instrument (HR).
- Builds that are not a release print `X.Y.Z+commit`; the Info box has a «How to cite» button and no e-mail.

### Changed
- Isotope score: each theoretical peak takes the closest observed peak.
- Fast RT-m/z map with many open files: the other files send their extent only; mzML scan tables read spectrum headers on bytes; the rolling baseline reuses its buffers.
- Choose samples: the file name is in the title and one dialog covers a whole folder. Draw has one Export button with a format dialog. Table compare takes time 0 as the default reference and the blank is optional.
- Rule `ring_opening_minus_co` of the TP rules is now −CO.
- MRM and SIM: two more dash patterns, 48 distinct colour and dash pairs; with one sample the first ion takes the file colour.

### Fixed
- mzML writer: tab and line breaks written as character references; English names for the trace unit and the centroid software; negative SCIEX collision energies written without the minus sign; the SCIEX start mass cut to 0.001 like msconvert; Agilent scans without peaks counted in the warnings; the unknown-level mzML fixed.
- `features.ms2_link` links only the MS2 scans of the table's polarity. `quant.curve`: an exclusion on a QC or unknown sample is marked and logged, not ignored. MRM ion ratios: a failed qualifier is no longer reported as unknown.
- Duplicates filter: rejected rows no longer hide neighbours. HR Dig names mixed formula changes with both signs (−H2+O). `tp.generate` keeps an imported origin that is a substring of another.
- App: dropping files on the window works after the loading screen too; temporary mzML files left by a crashed run are removed; Draw starts in the 1.0.0 app (no eval when Ketcher loads) and on a direct `#/draw` address; macOS keeps room for the traffic lights.
- Interface: one border on file colours, steady Drawing icons, no Flow flash, readable bar reading, Reset zoom and Subtract file selector; no dashed line at an ion with no peak in the scan; the TIC cursor stays thin under a parked mouse; phone panel headers wrap so the close button stays reachable; accessible names for the file visibility checkboxes and the map kind select.
- The Convert help on vendor files, and CLI audit fixes (ion formula takes `--json`, `--mcp-config` keeps the AppImage path).

## [1.0.1] - 2026-12-07

Fixes for the desktop app of 1.0.0 and small interface changes.

### Fixed
- Desktop app: after an update the window could stay blank (an older copy of the page from an earlier install was shown instead of the one that comes with the app). The app now sets aside a page folder made for another build.
- Desktop app: the title bar styles were lost after a page update, so the macOS window buttons covered the logo and the Data tab.
- Desktop app: the drawing editor stayed on «Loading the editor…» because the window's security policy blocked it; the editor frame now has its own policy (no network access).

### Changed
- Opening a SCIEX `.wiff` with Centroid off no longer adds a note per sample; the update notice reads «Update available» with a Download button.
- Release notes tell how to make the macOS command line runnable.

## [1.0.0] - 2026-12-07

First public release. mzLab is a free LC-MS analysis program for low-resolution triple-quadrupole (ESI+) data and for high-resolution non-targeted screening. It runs in the browser, as a desktop app and as a command line, and the three give the same results. Files never leave your computer.

### Added
- Site, desktop app and command line (`mzlab-cli`) built on one Rust engine; parity tests compare their outputs byte for byte. The site works offline after the first visit and can be installed from the browser. The desktop app for Mac, Windows and Linux is unsigned: steps to open it on a Mac are in `docs/download-app.md`.
- File reading: mzML (also with MS-Numpress), mzXML, ANDI `.cdf`, Thermo `.raw`, SCIEX `.wiff` with `.wiff.scan` (including the UV/Vis detector), Agilent `.D` folders (triple quadrupole, Q-TOF, DAD), Waters `.raw` folders, Shimadzu `.qgd` and `.lcd`, Bruker timsTOF `.d` folders. Every conversion to mzML writes an indexed file, the same bytes in the site, the app and the command line.
- Data view for low resolution: TIC, BPC, XIC and MRM chromatograms, spectra, RT×m/z map with a 3D view, automatic and manual peak integration, background correction, m/z calculator with adducts and a periodic table, a table of integrated peaks exportable to Excel.
- Quantitation: target lists over many files, calibration curves (weights 1/x to 1/y², internal standard, LOD and LOQ with S/N, logged exclusions) and first-order kinetics with the interval of k.
- High resolution: feature detection, alignment and gap filling into feature tables, grouping of the ions of one compound, blank subtraction, mass accuracy check, group statistics (Welch, ANOVA with Benjamini-Hochberg, PCA), identification levels on the Schymanski scale, elemental formulas with isotope patterns, MS2 comparison with spectral libraries, in silico fragmentation and an MSn fragmentation graph.
- Transformation products: a search that pairs a parent compound with candidate products, a product network, substitution positions in isomers and exchange files for BioTransformer and ECOSAR.
- Flow: a graphical workflow editor with saved plans (`mzflow/2`), a provenance record for every run and a `flow archive` ZIP that can be read without mzLab (indexed mzML, CSV, mzTab-M, checksums).
- Draw: chemical structure editor (Ketcher) with formula and mass under each structure and export to PNG, JPEG, SVG and `.ket`.
- Command line for AI agents: `--json` output with stable keys, distinct exit codes, data on stdout and progress on stderr, `--dry-run` where it makes sense, and a machine-readable command catalogue. Prebuilt binaries for Linux, macOS and Windows are attached to the release, with an install script for Linux and macOS (`tools/install.sh`).
- Reproducibility: every automatic choice is logged, results carry the evidence behind them (scores, errors, parameters), and the citation of mzLab is printed by `--help` and `--version`.
- Accessibility checked against WCAG 2.2 AA with axe; interface in English only.
- Licences and supply chain: code under MIT, example files under CC0, third-party notices in `THIRD-PARTY-LICENSES.md`, CycloneDX software bills of materials, licence checks with `cargo-deny`, Dependabot and a security policy (`SECURITY.md`).
- Release flow on the tag `vX.Y.Z`: site zip, installers, command-line binaries, `SHA256SUMS` and SBOM.

