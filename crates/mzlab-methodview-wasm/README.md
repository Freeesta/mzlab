# mzlab-methodview-wasm

wasm-bindgen bridge of the LC and diode-array views of `file method` (`mzlab_core::methodview::attach`): the `lc` and `dad` parts added to the `file_method/1` document, as the CLI and the app write them.
A `.wasm` of its own (`methodview`) so that `filemethod` does not carry the view code; loaded on the first request by `mzlab/web/rust-filemethod.js`. Errors are JSON `{"error_key","params"}` strings.
