# Find in installed libraries

One lookup of a name, formula, InChIKey or precursor m/z in the metadata of several libraries at once (see `libraries.md` for the libraries themselves). Peaks are never read.

- `crates/mzlab-lib/src/find.rs`, schema `lib-find/1` (`docs/schemi/lib-find-1.json`): `Catalog` (the entries of one library without peaks, from a text file, a `.mzlib` in memory or an `.mzlib` read through a `Source`) and `find_catalogs`.
- `by` is `auto` (a number is an m/z, 14 capitals or a full InChIKey an InChIKey, capitals with digits a formula, else a name), `name` (contains, or the whole name with `exact`), `formula`, `inchikey` (14 letters match the skeleton) or `mz` (`ppm`, default 10).
- `duplicates` lists a compound (InChIKey skeleton, adduct, polarity) that is among the hits of more than one library. It is a warning, never a merge.
- One function for the three halves: the site calls `Finder` of the libraries `.wasm` (worker command `find`, `libreria-find.js`, form in `libreria-trova.js`), the app the `libfind` op, the CLI `mzlab-cli lib find VALUE LIBRARY...`.
- Tests: `crates/mzlab-lib/src/find_tests.rs`, `crates/mzlab-cli/src/lib_find_cmd_tests.rs`, `crates/mzlab-desktop/tests/parity_libfind.rs` (app and `.wasm` leg, `tests/test_libfind_wasm.py`), `tests_e2e/e2e_library_find.py`.
- Not done yet (issue #5615): the link of personal lists to blanks (the issue asks what is linked to what).

## Portable list of the installed libraries (`lib-manifest/1`)

- `crates/mzlab-lib/src/manifest.rs`, schema `lib-manifest/1` (`docs/schemi/lib-manifest-1.json`): per library `name`, `kind`, `tech`, `source`, `version`, `sha256` of the source, `fingerprint` of the content (the SHA-256 of a text file, the content id of an `.mzlib`), `spectra`, `licenses`. A text library has no source or version.
- With an `against` list (made on another machine) the document also has `diff`: `same` (equal fingerprint), `changed` (same source, another version), `only_here`, `only_there`. Nothing is downloaded or changed.
- One function for the three halves: `Finder.manifest` of the libraries `.wasm` (worker command `find` with `op: "manifest"`; buttons in the same section of the Library window), the `libmanifest` op of the app, `mzlab-cli lib manifest FILE... [--against LIST.json]`.
- Tests: `manifest_tests.rs`, `lib_manifest_cmd_tests.rs`, `parity_libfind.rs`, `tests_e2e/e2e_library_find.py`.
