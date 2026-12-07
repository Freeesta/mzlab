# mzlab-filemethod-wasm

wasm-bindgen bridge of `file method` (`mzlab_core::filemethod`): the `file_method/1` document of a sample (tandem-MS parameters, name and precursor check) from the `method/1` and `items/1` texts, the same function as `mzlab-cli file method`.
A `.wasm` of its own (`filemethod`), loaded on the first request by `mzlab/web/rust-filemethod.js`. Errors are JSON `{"error_key","params"}` strings.
