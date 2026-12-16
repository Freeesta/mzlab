# mzlab-ms2annot-wasm

wasm-bindgen bridge that annotates MS2 peaks with formulas and neutral losses (`ms2-annot/1`), the same document as `mzlab-cli ms2 annotate`.
The page fetches it only when needed; the native CLI and app answer with the same bytes. Errors are JSON `{"error_key", "params"}`.
