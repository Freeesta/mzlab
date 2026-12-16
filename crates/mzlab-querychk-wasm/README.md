# mzlab-querychk-wasm

wasm-bindgen bridge for the library query checks, precursor purity and isotope score (`querychecks/1`), the same document as `mzlab-cli ms2 checks`.
The page fetches it only when needed; the native CLI and app answer with the same bytes. Errors are JSON `{"error_key", "params"}`.
