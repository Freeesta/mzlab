# mzlab-cmdfuzzy-wasm

wasm-bindgen bridge of the command part of the search box: the `cmd-fuzzy/1` route (`mzlab_core::cmdfuzzy::route`), which the app answers too.
A `.wasm` of its own (`cmdfuzzy`), loaded on the first `api/cmd_fuzzy` request by `mzlab/web/rust-worker.js`. Errors are JSON `{"error_key","params"}` strings.
