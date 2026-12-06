Read docs/coda/BRIEF.md.

# APP-DOWNLOAD-INDEXED: the app's «Download .mzML» writes the indexed file of `file convert`

**Goal.** The mzML the desktop app saves from «Download .mzML» of a maker's sample is the file `mzlab-cli file convert` writes, byte for byte.

**Why.** The app's `nat2mzml` (`crates/mzlab-desktop/src/rpc_nat.rs`) writes the plain `<mzML>` form (`Conversion` with no `steps`), while the CLI and the site's `sciex` module (`to_mzml_with`) write `indexedmzML` (offsets and checksum). DAD-DELAY-UI found that only the wrapper differs: `parity_dad_delay.rs` compares the `<mzML>` element alone.

**Read first.** `rpc_nat.rs` `nat_to_mzml`, `crates/mzlab-lettori-wasm/src/reading.rs` `to_mzml_with`, `crates/mzlab-cli/src/flow_base.rs` `write_mzml_with`, `crates/mzlab-desktop/tests/parity_dad_delay.rs`.

**Done means.** `nat2mzml` writes `steps: Some(&[])`; `parity_dad_delay.rs` compares whole files; the app's validator check still passes. The site engine's `native_to_mzml` route is listed in the PR as it is.

**Out of scope.** The site's engine writer; the compression choices.

**Follow-ups.** Closing step of the brief.
