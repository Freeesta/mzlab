# mzlab-ion-wasm

wasm-bindgen bridge for the search box when it reads a SMILES or a formula with a free adduct such as `[2M+Na]+` (`search-ion/1`).
The page fetches it only when needed; the native CLI and app answer with the same bytes. Errors are JSON `{"error_key", "params"}`.
