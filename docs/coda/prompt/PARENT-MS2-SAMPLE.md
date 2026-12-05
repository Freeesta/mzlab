Read docs/coda/BRIEF.md.

# PARENT-MS2-SAMPLE: The parent card keeps the sample of a multi-sample vendor file

**Goal.** A reference MS2 in a `.wiff` with several samples names its sample on the card: `mol parent --ms2 FILE --scan N --sample ID` writes `ms2.sample`, `mol parent-ms2 --card` takes it, and the Flow parent card lets the user choose the sample.

**Why.** Follow-up of PARENT-MS2-VENDOR. `parentms2/1` reads a vendor file, but `parent/1` keeps only `{file, sha256, scan}`, so the card of a multi-sample `.wiff` reads the first sample unless the CLI is given `--sample`; the Flow card always reads the first (its `source.sample` says so).

**Read first.** `docs/agenti/parent-card.md` (sections "Reference MS2 check" and the vendor lines), `crates/mzlab-core/src/parentms2_set.rs`, `crates/mzlab-cli/src/mol_parent_cmd.rs`, `flow/lazy/flow-parent-card.js`.

**Done means.** `ms2.sample` is written only when a sample was given (cards without it keep their bytes; schema `parent-1.json` updated); `mol parent-ms2 --card` uses it, `--sample` still wins; the Flow card offers the samples of the file (`native_samples`) and keeps the choice. Site, app and CLI with a byte-for-byte parity test (wasm leg fails, not skips, in CI). Synthetic data only (`tools/wiff_riferimento.py` `prodotto.wiff`).

**Out of scope.** Reading from disk in the app (PARENT-MS2-APP-BIG).

**Follow-ups.** Closing step of the brief: delete your row and this file; delete your id from the `needs first` cells; name each concrete follow-up in the PR body and add its row and prompt.
