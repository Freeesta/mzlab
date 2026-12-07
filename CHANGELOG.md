# Changelog

Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions: [SemVer](https://semver.org/) `MAJOR.MINOR.PATCH` (the first release is 1.0.0). Written in English only: the section of a tag becomes the text of its GitHub release (`tools/versione.py --note`, `tools/note_release.py`). Sections: Added / Changed / Fixed.

Before putting the tag `vX.Y.Z`: move the entries of «Unreleased» below into the section `## [X.Y.Z] - YYYY-MM-DD`, bring the same version into `Cargo.toml`, `crates/mzlab-desktop/tauri.conf.json` and `CITATION.cff` (`python3 tools/versione.py --tag vX.Y.Z` checks it), then see `docs/agenti/release.md`.

## [Unreleased]

### Added
- Desktop app, always up to date: every change of `main` that touches the engine, the page or the bundle rebuilds the app for Mac, Windows and Linux and replaces the files of the pre-release `app-prebuilt` (never a release, unsigned); its notes name the commit and the date, the About box of the app shows them too, with a link to the download. Steps to open an unsigned app on a Mac: `docs/download-app.md`.
- Desktop app: a double click on an `.mzML` or Thermo `.raw` file opens it in the Data view (file associations of the installers); with the app already open the file goes into the same window, no second copy starts. Agilent `.D`, Bruker `.d` and Waters `.raw` folders cannot be associated: drag them onto the window or use «Open».
- Desktop app: when a file is opened this way, every other time the app asks whether to make mzLab the default app for these files (with the steps for Windows, Mac and Linux) until you answer «Yes» or «Don't ask again»; Settings → «Default app» asks again.
- Command line for older lab computers: a release also carries `mzlab-cli` for 64-bit Windows 10 and 11 (`mzlab-cli-windows-x86_64.exe`, needs no Visual C++ runtime) and for Intel Macs from macOS 10.12 (`mzlab-cli-macos-x86_64`), unsigned, in `SHA256SUMS`; `tools/install.sh` picks the Intel one on an Intel Mac.
- Command line: `tools/install.sh` installs the prebuilt `mzlab-cli` of the latest release on Linux (x86_64, aarch64) and macOS (Apple silicon) in one line, checked against `SHA256SUMS`, without sudo: `curl -fsSL https://raw.githubusercontent.com/Freeesta/mzlab/main/tools/install.sh | sh`.

### Changed
- Clearer button icons: «About» is an «i» in a circle (no longer a speech bubble); full screen has corners, unlike «Enlarge panel»; «Reset zoom» is a house; the three integration tools share one peak with a sparkle, a pencil or a cross; spectrum settings show sliders; background correction at rest shows a spectrum with a minus and the corrections summary a checklist (no more ⊘ and ⊖); a spectrum that follows no chromatogram shows a broken chain; «Load more files» is a «+» (no upload arrow); «Close all panels» shows stacked windows; Flow «Show at 100%» reads 1:1.
- Flow, «Detect features»: «Maximum gap» counts the scans a trace may miss between two of its points (0 = consecutive scans), as in «Fill gaps»; the default is 1, the same traces as before. Plans and presets saved with the old count (step version 1) are converted on opening (N becomes N − 1) and give the same feature table.
- Every entry of the right-click menu (spectrum, chromatogram, XIC, MRM, map) has its own icon on the left, in the colours of the theme.
- Right-click menu of spectrum, chromatogram, XIC and MRM: entries that do not apply right now stay in place, greyed out, instead of disappearing («Reset zoom», «Edit/Delete annotation», interval average, isotope profile, drawn formulas, MS² of the peak, MassBank/SIRIUS exports). Only entries that do not concern that data stay hidden (HR only, bench only, MS² only).
- «Reset zoom» is always the first entry, the annotations always the last.
- «Copy value» is also available in high-resolution spectra.
- Double click on a plot runs the same action as the menu: edit the annotation, otherwise reset the zoom, otherwise the spectrum at that RT (chromatogram) or the whole spectrum (spectrum).
- The right-click menu and the palette (⌘K) offer the panel layout: place next to, move up/down, full width, equal widths, reset.
- The «Drag here to place side by side» hint appears only once; new «Place side by side» step in the «Tools and moves» tour; balloons never overlap.
- New option in Settings «Spectrum next to the chromatogram» (off by default): the spectrum opened with a double click goes on the same row as the chromatogram when there is room; Ctrl+Z undoes it.
- The command-line binaries of a release have fixed names without the version (`mzlab-cli-linux-x86_64`, `mzlab-cli-linux-aarch64`, `mzlab-cli-macos-aarch64`), so `releases/latest/download/` always reaches them.

### Fixed
- Converted mzML files now pass the PSI schema for every maker: the instrument configuration lists a source, an analyzer and a detector in order (a kind the file does not give is its generic parent term), and the serial number comes before the model text. The centroid copy of a profile mzML is an indexed mzML with its SHA-1, like the other converted files.

## [1.0.0] - 2026-10-20

First public release.

### Added
- mzLab in the browser (GitHub Pages) and as a desktop app: Data view per file for low and high resolution (chromatograms, spectra, RT×m/z map, MRM, integration, MS2 and libraries), Drawing (Ketcher); English-only interface.
- Direct reading of Thermo `.raw`, SCIEX `.wiff` (with `.wiff.scan`) files and Agilent `.D` folders (also those with a `.m` method, with a dedicated message for `.D`); other formats (Waters, Shimadzu, Bruker) are converted to mzML with MSConvert.
- Desktop app: notice of a new version, read from the GitHub releases; the (i) box links «Download the desktop app».
- Desktop app: Tabui and the Pipeline panel with native computation (table, QC, export and report, file roles).
- RT×m/z map: axis lock with Shift, continuous-profile side spectrum and a tile pyramid computed in Rust.
- File list: click = active file, double click = only this one, Ctrl/Cmd+click and Shift+click for multiple selections; default colours «Per file» (never grey or dashed without times).
- Smooth loading: the first file of the list opens at once; the loading table moves from one field to the next with one click.
- Licences: code MIT, example files CC0, third-party material in `THIRD-PARTY-LICENSES.md`.
- Accessibility (WCAG 2.2 AA) checked with axe on Data, HR bench, Drawing and the tour.
- Security policy (`SECURITY.md`), Dependabot, licence checks with `cargo-deny`, CycloneDX SBOM.
- Guides for students and teachers, privacy, accessibility and the hosting plan B in `docs/users/`.
- Release flow on the tag `vX.Y.Z`: site zip, installers for macOS, Windows and Linux, `SHA256SUMS`, SBOM.
