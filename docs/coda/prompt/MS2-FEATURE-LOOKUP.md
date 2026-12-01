Read docs/coda/BRIEF.md.

# MS2-FEATURE-LOOKUP: `spectra.ms2` with a feature table walks the whole table for every MS2 scan

**Goal.** Linking each MS2 scan to its feature costs a window lookup, not a pass over every row with a parse of its text, and the MGF bytes do not change.

**Why.** AUDIT-A, S3, measured on `origin/main` fef1f149 (4 vCPU, release build, `ms2_text` on synthetic data, one file). Without and with the features table: 20,000 MS2 scans x 12,000 rows: 1.24 s and 10.3 s; 50,000 x 20,000: 3.1 s and 41.2 s; 100,000 x 50,000: 6.35 s and 199.6 s. `feature_of` (`crates/mzlab-feat/src/flow_ms2.rs:194-209`) filters all the rows for every scan and parses the m/z, RT and area cells from strings each time, then `min_by` parses the m/z again; `read_table` (`:23-50`) keeps the table as `Vec<Vec<String>>`, one `String` per cell. The cost is files x MS2 scans x rows; a DDA series of 12 files multiplies it by 12.

**Read first.** `crates/mzlab-feat/src/flow_ms2.rs` (`read_table`, `feature_of`, `ms2_text`) and its tests, `crates/mzlab-feat/src/steps/` entry of `spectra.ms2`; `docs/agenti/optimizations-tried.md`; `grep -n 'spectra.ms2' docs/agenti/INDICE.md`.

**Done means.** 1. Measure first on synthetic data of the three sizes above (a generated table and generated scans, nothing in the repo): time with and without the table. 2. The numeric columns (m/z, RT, the area of each file) are parsed once when the table is read; the rows are looked up through an order by m/z (binary search of the precursor window, then the RT and area tests). Other cells stay text only if the output needs them. 3. Same answer: the closest row in m/z, the first row of the table on a tie, rows with an unparsable m/z or RT never match, a file without an area column accepts every row (as today). Byte-identical MGF on the existing goldens and on a new test with ties, a missing area column and an empty table. 4. Target: the run with the table within 1.5 times the run without it at 100,000 scans x 50,000 rows (from 31 times today); state the numbers reached. 5. A regression test that counts row comparisons on a small case (no timing in CI). 6. Before and after in the PR body and one line in the measurements file of the area (docs <= 25,600 B). 7. Parity site (.wasm) = app = CLI byte for byte (existing tests green, the wasm leg failing, not skipping); `hr` `.wasm` size before and after: about 2 KB of room, the cap is not raised.

**Out of scope.** The same pattern in `flow_screen_suspects/evidence.rs:55-75` (`fragments_of`, rows x scans) and `dia.rs`: name them as follow-ups with a measurement if they hold; the MGF format; how the scans are read from the mzML.

**Follow-ups.** Closing step of the brief.
