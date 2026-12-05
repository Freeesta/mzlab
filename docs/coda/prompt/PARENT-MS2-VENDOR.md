Read docs/coda/BRIEF.md.

# PARENT-MS2-VENDOR: The reference MS2 of the parent card from a vendor file

**Goal.** `mzlab-cli mol parent-ms2 FILE`, the Flow parent card and the app read the reference MS2 scan from a Thermo `.raw`, a SCIEX `.wiff` (+ `.wiff.scan`) or an Agilent `.d`, not only from an mzML.

**Why.** Follow-up of PARENT-MS2-SCAN. `mzlab_core::parentms2::check` streams an mzML (one pass: SHA-256 and the spectrum of the scan). A reference spectrum recorded on the instrument is a vendor file; today the mzML reader refuses it and the user must convert it first.

**Read first.** `docs/agenti/parent-card.md` (section "Reference MS2 check"), `crates/mzlab-core/src/parentms2.rs`, `docs/agenti/native-reading.md`, `docs/agenti/readers-module.md`.

**Done means.** The scan number of a vendor file follows the rule of `spectrum get --scan` for that file; the SHA-256 stays the hash of the file the card names (for a `.wiff`, say which file); `parentms2/1` keeps its keys (new keys only if needed, schema updated). The function in the site (lazy reader `.wasm` + OPFS, no growth of the engine module beyond the per-PR rule), the app and the CLI with a byte-for-byte parity test (the wasm leg fails, not skips, in CI). Synthetic data only. No existing output byte changes.

**Out of scope.** Matching the reference MS2 to a feature table.

**Follow-ups.** Closing step of the brief: delete your row and this file; delete your id from the `needs first` cells; name each concrete follow-up in the PR body and add its row and prompt.
