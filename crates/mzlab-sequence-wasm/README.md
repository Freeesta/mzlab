# mzlab-sequence-wasm

wasm-bindgen bridge of the Thermo sequence reader (`mzlab_core::sequence`, `sequence/1`), which `mzlab-cli file sequence` and the app answer too.
A `.wasm` of its own (`sequence`), loaded when the first `.sld` file is dropped, by `mzlab/web/rust-sequence.js`. Errors are JSON `{"error_key","params"}` strings.
