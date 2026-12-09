# Legal notes

Plain statements on what mzLab is, what it is not and what it sends. The licence of the code is in [`LICENSE`](LICENSE) (MIT); third-party material and its licences are in [`THIRD-PARTY-LICENSES.md`](THIRD-PARTY-LICENSES.md).

## Intended use and no warranty
- mzLab is research and teaching software. It is not a medical device and is not meant for diagnostic, clinical or forensic decisions, nor as the sole basis of a regulatory or legal compliance decision.
- It is provided "as is", without warranty of any kind, as the MIT licence states. Check important results against the instrument software or another validated method; which readers have been compared with an independent converter is in [`docs/reader-coverage.md`](docs/reader-coverage.md).
- The regulatory lists in `normative/` are copies of public texts for convenience: only the official publications are authoritative.

## Independence and trademarks
mzLab is an independent project. It is not affiliated with, endorsed by or sponsored by any instrument maker, software company or data provider named in the program or in this repository.

Thermo Fisher Scientific, Thermo, Orbitrap and Xcalibur; SCIEX, QTRAP and Analyst; Agilent and MassHunter; Waters and MassLynx; Bruker and timsTOF; Shimadzu; Microsoft, Windows and Edge; Apple, macOS and Safari; Google and Chrome; Mozilla and Firefox; GitHub; Anthropic and Claude; and every other product or company name used here are trademarks or registered trademarks of their owners. They are used only to say which files, instruments or programs mzLab works with or was compared with.

## Instrument file formats
- The readers of instrument files are written for interoperability from the observation of files and of public documentation. They contain no code, library or SDK of an instrument maker, and none is distributed with mzLab.
- Vendor libraries (for example through ProteoWizard msconvert) are used only outside the product, on the maintainer's computer under their own licences, to produce reference files for comparison. They never enter this repository, the site, the desktop app or the CI.
- Formats protected by encryption (for example SCIEX `.wiff2`) are not read and no protection is circumvented: such files must be exported to an open format with the instrument software.

## Privacy
- Your files are opened and analysed on your computer, in the browser or in the desktop app. mzLab sends them nowhere, sets no tracking cookie and has no analytics. Settings, sessions and drawings stay in the browser's storage on your computer.
- The site is hosted on GitHub Pages: GitHub, as the host, may keep technical logs of page requests (such as IP addresses) under the [GitHub Privacy Statement](https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement). mzLab receives none of them.
- Optional network functions, each started by you: library and list packages downloaded from the same site on request; links that open external sites (PubChem, BioTransformer and similar) with what you searched for in the address; a bug report, which opens a public GitHub issue that you read and submit yourself.
- The desktop app contacts the network only for its updates, and never sends your data or files: once a day at start a silent check of the published site (`https://freeesta.github.io/mzlab/static/manifest.json`), with nothing downloaded until you press "Check for updates"; and, only if you turn on "Tell me about newer builds" in Settings (off by default), once a day a request to `https://api.github.com/repos/Freeesta/mzlab/releases/latest`.
- The optional assistant is off by default. It sends a request only after you turn it on and give consent; the consent box shows what is sent and to whom. Raw files are never sent.

## Spectral libraries and data
Library packages keep the licence and the attribution of every record (MassBank records under CC0, CC BY or CC BY-SA; records with a non-commercial licence are left out). Packages from PubChemLite, NORMAN SusDat and PubChem Transformations carry their CC BY 4.0 attribution. Details in [`THIRD-PARTY-LICENSES.md`](THIRD-PARTY-LICENSES.md). The example files in `mzlab/web/esempi/` are synthetic (CC0 1.0).

## Contact
A rights holder who thinks something here is wrong can open an issue in the repository or write through [`SECURITY.md`](SECURITY.md); it will be looked at and corrected promptly.
