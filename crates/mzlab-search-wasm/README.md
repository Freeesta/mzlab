# mzlab-search-wasm

wasm-bindgen bridge of the search box: the `search/1` route (`mzlab_core::search_box::route`), which `mzlab-cli search` and the app answer too.
A `.wasm` of its own (`search`), loaded on the first `api/search` request by `mzlab/web/rust-worker.js`. Errors are JSON `{"error_key","params"}` strings.
