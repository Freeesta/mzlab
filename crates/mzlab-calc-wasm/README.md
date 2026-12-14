# mzlab-calc-wasm

wasm-bindgen bridge of the calculations of the search box: the full `search/1` route (`mzlab_core::search_box::route`) with two masses, windows, resolving power, conversions, dilutions and series, which `mzlab-cli search` and the app answer too.
A `.wasm` of its own (`calc`), loaded by `mzlab/web/rust-worker.js` when the light `search` module answers `{"delegate":"calc"}`. Errors are JSON `{"error_key","params"}` strings.
