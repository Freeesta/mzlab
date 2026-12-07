Read docs/coda/BRIEF.md.

# ROW-TRACES-HR-WINDOW: the XIC of a high-resolution row uses 5 ppm, its summaries 15 ppm

**Goal.** On a high-resolution table the XIC of `row_traces/2` is drawn in the same m/z window as the summaries of `row/2` (`Recipe::row_window`, 15 ppm), so the chart and the numbers beside it describe the same peak.

**Why.** ROW-TRACES-AXIS made the traces follow the table on the Da axis and in polarity, and kept the old 5 ppm on a high-resolution table (`crates/mzlab-feat/src/rowlook.rs`, `DEFAULT_PPM`) so that its bytes did not move. The summaries of a row (`rowmeta`, `Recipe::row_window` in `recipe.rs`) look for the peak in 15 ppm. An ion that wanders 8 ppm shows a peak in the summaries and a thin or empty XIC.

**Read first.** `crates/mzlab-feat/src/rowlook.rs` (`look`, `DEFAULT_PPM`), `crates/mzlab-feat/src/recipe.rs` (`row_window`, `unit_window_text`), `crates/mzlab-feat/src/rowmeta.rs` (`WINDOW_PPM`), `crates/mzlab-cli/src/table_row_axis_tests.rs`, `tests/test_row_traces_axis_wasm.py`.

**Done means.** 1. A test on a synthetic high-resolution series whose ion wanders 8 ppm between scans: the XIC holds its apex (within 20 % of the table height) with no `--ppm`; it fails on main. 2. `look` returns the window of `row_window` for a high-resolution table; an explicit `--ppm` still wins. 3. The PR body lists every changed fixture and says the bytes of high-resolution `row_traces/2` change (only the window and the points inside it). 4. Parity site = app = CLI, the wasm leg failing, not skipping, in CI; size of the `table` `.wasm` before and after.

**Out of scope.** The summaries themselves, new charts, the MS1 and MS2 selection.

**Follow-ups.** Closing step of the brief: the PR body's `## Queue` section lists this row to remove and one row plus prompt text per concrete follow-up.
