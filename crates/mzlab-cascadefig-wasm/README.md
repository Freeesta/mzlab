# mzlab-cascadefig-wasm

wasm-bindgen bridge that writes the SVG of the RT x m/z cascade figure (`cascade-figure/1`), the same bytes as `mzlab-cli trace cascade --figure`.
The page fetches it only when needed; the native CLI and app answer with the same bytes. Errors are JSON `{"error_key", "params"}`.
