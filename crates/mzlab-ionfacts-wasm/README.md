# mzlab-ionfacts-wasm

wasm-bindgen bridge of the ion-scale method values of `raw xic --ions` (`mzlab_core::ionfacts`): the values the `method/1` text of a file gives, which the page appends to `api/rawxic`.
A `.wasm` of its own (`ionfacts`), loaded on the first request by `mzlab/web/rust-filemethod.js`. Errors are JSON `{"error_key","params"}` strings.
