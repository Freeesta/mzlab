# Provisional TIC in the chromatogram panel

The provisional TIC (`tic-provvisorio.js`, `map-loading.md` step 6) is the MS1 rt/TIC of the scan table (`early_tic` of the `mzlab-index` event), the trace the file declares, not a result. It is drawn at once in the chromatogram panel the first file of a loading will open in.

- **Before the session**: `TICPROV.sync` makes a real chromatogram panel (`addPanel`, tab `"pre"`, height of `ticSpecHeights` in `tabs.js`) whose series is the early trace (`p._pre`, read by `seriesOf` in `grafici.js`): same axes, colours, zoom (Ctrl/Cmd + wheel, drag), data table. `workState` (`area-lavoro.js`) shows the panels while it exists.
- **Marker**: the header says «Indexing N %» (`.pre-ix`, `role=status`, `load.tprov.ix`); the panel has `aria-busy` and class `pre`, its tools, controls, title and the panel bar `#pbar` are `inert` until the index.
- **Takeover**: `bootSession0` keeps the panel on the first load (`TICPROV.panel()`); the first layout of its file (`defaultLayoutTab`, `TICPROV.adopt`) takes the same object: canvas, zoom and cursor stay, the tab becomes the file's, `_pre` goes, and the engine's `api/chrom` trace replaces the early one in place (equal point by point). The spectrum, XIC and map come with the layout.
- **Removal**: a saved layout (`restoreUi`), or a first file that is not this one, MS2, MRM, an infusion or a blank, removes it (`TICPROV.drop`, `settle` after `showFirst` in `open-now.js`). «Cancel» or a failed load removes it too. `uiSave` never saves it.
- **Desktop**: the same code; the app sends `early_tic` from its own index progress (`idx_progress.rs`, PR 4502).
- **Test**: `tests_e2e/e2e_tic_provvisorio.py` (panel before the session, zoom kept, same canvas, engine TIC = early TIC point by point, «Cancel»). Gesture measure: `python3 tools/bench_tic_provvisorio.py` (gestures on `.pnl.pre`).
- **XIC while it waits**: for a vendor sample the header has an «XIC m/z» field that opens an XIC read from the scans under the TIC (`xic-provvisorio.js`, `xic-before-index.md`); `adopt` and `drop` take it along.
- **Thermo `.raw` from the scan head** (RAW-OPEN-PREVIEW): `opentfraw::RawFileReader::scan_head` reads what `open` reads up to the scan events
  (header, run header, scan index, events) and nothing else; `rawreader::early_tic` gives `readers::tic_ms1` of the index from it, bit for bit
  (`crates/mzlab-core/tests/raw_early_tic.rs`: every `.raw` of the data repository, the synthetic TSQ `.raw` in every run, no read outside those regions).
  A v66 SRM run whose levels need the transition table gets none (the index is read as before). Site: `early_tic` of the `thermo` module
  (`crates/mzlab-lettori-wasm/src/early_tic.rs`), called by `idx-worker.js` `early` before `native_early_tic`; CLI: `raw info --tic`.
  6916-scan Orbitrap file: 0.024 s and 35 blocks of 256 KB before, 0.004 s and 20 blocks (`raw_times`, phase «early TIC»).
