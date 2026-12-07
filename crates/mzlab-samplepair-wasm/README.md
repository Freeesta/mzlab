# mzlab-samplepair-wasm

wasm-bindgen bridge of the pairing check of a `samples/1` with the files of a series: the samples `pair` op (`mzlab_core::samples::pair_route`), which `mzlab-cli sample pair --json` and the app answer too.
A `.wasm` of its own (`samplepair`), loaded on the first `api/samples/pair` request by `mzlab/web/rust-rolewords.js`. Errors are JSON `{"error_key","params"}` strings.
