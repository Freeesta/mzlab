Read docs/coda/BRIEF.md.

# THIRD-PARTY-FULL: complete licence notices of compiled dependencies

**Goal.** `THIRD-PARTY-LICENSES.md` names the main third-party parts by hand, but the `.wasm` modules of the site, the desktop app and the CLI binaries are compiled from about 600 crates (`Cargo.lock`), most MIT or Apache-2.0 (allowed list in `deny.toml`), and their licences ask that the copyright and licence text travel with copies, binaries included. The Ketcher bundle (`mzlab/web/vendor/ketcher/`) also carries npm packages (React and others) whose notices are only partly kept in the minified files. The desktop bundle and the CLI archives ship no notices file at all. Generate the full notices and ship them everywhere mzLab is distributed.

**Read first.** `THIRD-PARTY-LICENSES.md`, `deny.toml`, `tools/build_site.py` (licence copy), `docs/agenti/cli-agenti.md`, the desktop bundle config in `crates/mzlab-desktop`, `.github/workflows/release.yml`.

**Do.**
- A small tool in `tools/` (Python, no new heavy dependency; `cargo metadata` plus the licence files in the cargo registry, or `cargo about` if it is light enough to install in CI) that writes `THIRD-PARTY-NOTICES.txt`: per crate name, version, licence expression and the licence text, deduplicated by identical text; one section per product (site `.wasm`, desktop, CLI) or one union file, your choice, stated in the PR.
- Ketcher: list the npm packages of Ketcher 3.18.0 bundled in `assets/` (from Ketcher's own lock file at that tag, read on GitHub) with licence and text, in the same file.
- Ship it: site root (next to `LICENSE` in `tools/build_site.py`), desktop bundle resources (`crates/mzlab-desktop`), CLI release archives (`.github/workflows/release.yml`). CLI route: `mzlab-cli licenses [--json]` prints the same list (stable keys, listed in the catalogs).
- A test fails when `Cargo.lock` changes and the generated file is stale (generated files are regenerated with their tool, never by hand).
- `THIRD-PARTY-LICENSES.md` keeps its hand table and points to the generated file.

**Done means.** The three products carry the notices; `mzlab-cli licenses --json` works; the staleness test passes; `cargo deny check licenses` still green; `python3 tools/pre_pr.py` green.

**Out of scope.** Changing dependencies or the allowed licence list.

**Follow-ups.** Closing step of the brief.
