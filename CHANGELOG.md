# Changelog

Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions: [SemVer](https://semver.org/) `MAJOR.MINOR.PATCH` (the first release is 1.0.0). Written in English only: the section of a tag becomes the text of its GitHub release (`tools/versione.py --note`, `tools/note_release.py`). Sections: Added / Changed / Fixed.

Before putting the tag `vX.Y.Z`: move the entries of «Unreleased» below into the section `## [X.Y.Z] - YYYY-MM-DD`, bring the same version into `Cargo.toml`, `crates/mzlab-desktop/tauri.conf.json` and `CITATION.cff` (`python3 tools/versione.py --tag vX.Y.Z` checks it), then see `docs/agenti/release.md`.

## [Unreleased]

## [1.0.1] - 2026-12-08

Fixes for the desktop app of 1.0.0, many fixes in readers and writers, and small interface changes.

### Fixed
- Desktop app: after an update the window could stay blank (an older copy of the page from an earlier install was shown instead of the one that comes with the app). The app now sets aside a page folder made for another build.
- Desktop app: the title bar styles were lost after a page update, so the macOS window buttons covered the logo and the Data tab.
- Desktop app: the drawing editor stayed on «Loading the editor…» because the window's security policy blocked it; the editor frame now has its own policy (no network access).
- MRM/SIM: a failed qualifier ion ratio is no longer reported as unknown; with one sample the first ion takes the file colour; two more dash patterns keep 48 distinct colour and dash pairs.
- Quantitation: excluding a QC or an unknown sample on a calibration curve is marked and logged instead of ignored.
- Desktop app: files dropped on the window work after the loading screen too; temporary mzML files left by a crashed run are removed.
- Writing mzML: tabs and line breaks in text are written as character references; SCIEX negative collision energies are written without the minus sign; the start mass of SCIEX scans is cut to 0.001 like msconvert; trace unit and centroid software names are in English.
- Agilent files: scans without peaks are counted in the warnings.
- Features: `features.ms2_link` links only MS2 scans of the polarity of the table; the duplicates filter no longer lets rejected rows hide neighbours; mixed formula changes with both signs (such as -H2+O) are named.
- Table compare: time 0 is the default reference and the blank is optional.
- Phone layout: panel headers wrap so the close button stays reachable; file visibility checkboxes and the map kind select have accessible names.

### Changed
- Opening a SCIEX `.wiff` with Centroid off no longer adds a note per sample; the update notice reads «Update available» with a Download button.
- Release notes tell how to make the macOS command line runnable.
- The desktop app is also the command line and an MCP server for Claude Desktop (`mzlab cli ...`, `mzlab-cli mcp`); the app and the command line can share the index store (`--cache app`).
- Header like a side bar app: fixed panels button, Drawing panels on the left, own window buttons on Windows and Linux.
- The RT×m/z map shows feature-table rows as markers, linked both ways with the table; QC RSD columns appear in every feature row.
- `estimate --optimize` scores a grid of parameter variants; the unit-resolution defaults for noise floor and minimum height come from measured levels; `flow record --decisions` writes the decisions and who made them.
- Faster: spectrum headers of mzML files are scanned on bytes and the rolling baseline reuses its buffers.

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

