# Default library download

The rule behind the button "Download recommended libraries" (see `libraries.md` for the packages themselves).

- `crates/mzlab-lib/src/pick.rs`, schema `lib-default/1` (`docs/schemi/lib-default-1.json`): `pick(Counts, packages)` chooses by the MS2 scans (level 2 and up, with a precursor) of the open files.
- Only positive scans: the ESI+ packages. Only negative: ESI-. Both, or no file, or no MS2: both. A GC-EI file only (ChemStation `DATA.MS`): none. Packages of both polarities (standards) go with any pick.
- One function for the three halves: the site calls `lib_pick` of the libraries `.wasm` (worker command `pick`), the app the `libpick` op, the CLI `mzlab-cli lib default` (answer only, nothing is downloaded).
- Tests: `crates/mzlab-lib/src/pick_tests.rs` and `crates/mzlab-cli/src/lib_default_cmd_tests.rs`.
