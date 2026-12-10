Read docs/coda/BRIEF.md.

# RAW-TRAILER-ONCE: the trailer of a `.raw` scan costs the table as little as it can

**Goal.** Study and measures: `docs/studies/THERMO_OPEN_STUDY.md` (owner, 9 December 2026: opening a Thermo `.raw` must be faster than in the vendor's programs). After PR 4515 the scan table of a public Orbitrap DDA file (6916 scans) takes 0.11 s, of which decoding the points is 0.024 s: most of the rest is `scan_params` (the whole trailer record of each scan decoded) and `scan_metadata_with` in `rawreader/extra.rs::scan_extra`, to take a handful of labels (injection time, FAIMS voltage, resolution, master scan, charge, monoisotopic m/z, SPS masses). Profile it and remove what is not needed for a row: decode only the labels asked (`GenericRecord` already has `get_fields` and a shared label index), do not format the filter twice, reuse the buffers between scans.

**Read first.** `crates/mzlab-core/src/rawreader/extra.rs`, `crates/mzlab-core/src/rawreader.rs`, `vendor/opentfraw/src/generic_data.rs`, `vendor/opentfraw/src/reader.rs` (`scan_params`, `ScanParams`), `vendor/opentfraw/src/mzml.rs` (`scan_metadata_with`), `docs/agenti/thermo-speed.md`, `docs/agenti/optimizations-tried.md`.

**Measures.** `cargo run --release --example raw_times -p mzlab-core -- FILE.raw --no-cen --no-mzml --sha` («scan table» and «table + .mzidx + scratch», SHA-256 of the index printed), baseline binary built from `origin/main` first, 15 alternated launches, best; `valgrind --tool=callgrind` for the profile (no `perf` in the cloud). One row in `docs/agenti/measurements-speed.md`.

**Done means.** The scan table of an Orbitrap file at least 30 % faster with the same `.mzidx` SHA-256 on every `.raw` of the data repository; `crates/mzlab-core/tests/rows_reader_text.rs`, `raw_equivalence.rs` and `raw_parity.rs` green and unchanged; the `.wasm` of the Thermo readers module inside its cap (CI line). If the profile shows the time is elsewhere, say where with numbers and do that instead. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
