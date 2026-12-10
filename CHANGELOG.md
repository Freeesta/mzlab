# Changelog

Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions: [SemVer](https://semver.org/) `MAJOR.MINOR.PATCH` (the first release is 1.0.0). Written in English only: the section of a tag becomes the text of its GitHub release (`tools/versione.py --note`, `tools/note_release.py`). Sections: Added / Changed / Fixed.

Before putting the tag `vX.Y.Z`: move the entries of «Unreleased» below into the section `## [X.Y.Z] - YYYY-MM-DD`, bring the same version into `Cargo.toml`, `crates/mzlab-desktop/tauri.conf.json` and `CITATION.cff` (`python3 tools/versione.py --tag vX.Y.Z` checks it), then see `docs/agenti/release.md`.

## [Unreleased]

## [1.0.3] - 2026-12-10

### Added
- legal notes (intended use, trademarks, privacy) in LEGAL.md; the bug report button says the issue is public.
- the search box says where a typed m/z is in each open file (apex, intensity, MS2 scans) and `mzlab-cli raw where` does the same for agents.

### Changed
- Cancel of one job no longer ends the other requests of the worker
- Thermo SRM traces: polarity in the trace id like msconvert
- Time limit for the other CLI commands (--max-runtime, MZLAB_MAX_RUNTIME)
- Scan list: total ion current from the points when the mzML header has none
- Readers: comment before the run, decimal comma in MGF, mzXML error text
- MCP server hardening: log and reviews protected, path flags confined, non-UTF-8 lines
- Map points export: XIC window text with decimal points, through lang keys
- Update pages: reuse connections, 12 parallel downloads, progress as percent and MB
- App: ask to save the drawing on Cmd+Q and the menu too
- MS2 precursor: selected ion first, window centre as fallback
- Write the app name as mzLab in the desktop bundle
- a downloaded update is installed when mzLab is closed, unless something is still running.
- Draw: Ketcher starts when asked for from a hidden Draw page
- Header: no logo and no name; logo only in the Info box
- Hide the empty label frame after removing a peak label
- Drawing toolbar: grey hover and aligned side groups
- Choose samples: one-line controls, grouped files, fixed header
- Put the cursor line on the pixel of its axis tick
- the XIC preview on hover now works on low-resolution MS1 spectra too.
- Round line joins on chromatogram traces
- Neutral losses: the sum of two plausible neutrals is plausible
- macOS app: lights level with header buttons, opens maximised
- Draw: a Ketcher script that throws shows the failure at once
- Thermo reader: scan events with voltages, master scan, stepped NCE, FAIMS off
- Ion identity: a monomer and dimer pair that ties keeps one edge
- CLI: --json before the command name
- App: a mapped file that shrinks gives an error instead of ending the app
- Remove the six-dot handle from panel headers
- Center the buttons in the end-of-tour question
- Open side panels whole, without layout jumps
- Agilent triple-quad SRM chromatograms now carry their scan polarity in the mzML.
- Search: one ion by default, typeset ions, clearer isotope row; no Quick draw header
- mcp --config and a page: use mzLab from Claude in 5 minutes
- CLI messages: name the non-wiff file, hint names --cache
- Method: window opens at once, gradient starts at 0 min, clean eluent line
- Spectrum: click copies the m/z, MS2 marks win over peaks, readable precursor caption
- Add the high-resolution tour and show Take tour in HR mode
- the Spectral libraries window is simpler: what is loaded first, two clear ways to add a library, direct links to the best open libraries, rare settings folded away.
- Peak time labels: do not cover the trace, stay by their peak
- Make the automatic XIC preview readable
- CLI and MCP: schema key checks, typed flag schemas, summary within 32 KB
- App: the window opens where and how it was closed
- CLI: TLS config without the deprecated ring provider call
- Light mode: on battery only when the level is under 25 %
- the channel list shows full names, "BPC" is called "Base Peak", and the cell type menu became three "+" buttons.
- Remove mDa from the spectrum ruler
- Panels: the close X stays inside narrow MS2 panels
- Scan menu: drop File and instrument, the Method window is the one place
- the right-click menu of a panel no longer repeats «Enlarge panel»; use the button at the top right of the panel or the key F.
- 3D viewer: calmer window (More group, insets in the side panel, one hint line)
- the Method window opens faster on Thermo high-resolution files and instantly the second time.
- CLI: compact command listing back under its 32,000 B cap (red on main)

### Fixed
- the export of my data no longer includes start counters and session markers.
- the feature card page checks the structure drawing more strictly and forbids scripts and external resources.
- resolved isotope peaks and co-eluters on time-of-flight and ion-trap files are no longer dropped as Fourier side lobes.
- the RT correction now finds its anchors on low-intensity batches instead of silently doing nothing.
- high-resolution files in profile mode are centroided before feature detection, so one ion gives one row instead of several pieces; the log says so.
- the 3D map of a high-resolution file shows narrow peaks instead of walls (no empty rows between scans, background and noise removed by default) and its axis labels no longer sit on the ticks.
- «Check calibration» and the mass-accuracy report now show the lock mass declared in the method of Thermo and Waters files.

## [1.0.2] - 2026-12-09

New look, search and command-line features, and many reader and writer fixes since 1.0.1.

### Added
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

