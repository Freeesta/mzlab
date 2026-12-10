# mzlab-textread-wasm

wasm-bindgen bridge of the reader of typed text: the route `api/read` (`mzlab_core::textread::route`, `read/1`), which `mzlab-cli ion read` and the app answer too.
A `.wasm` of its own (`textread`), loaded on the first `api/read` request by `mzlab/web/rust-textread.js`. Errors are JSON `{"error_key","params"}` strings.
