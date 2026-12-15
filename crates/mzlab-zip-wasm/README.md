# mzlab-zip-wasm

wasm-bindgen bridge of `file unzip` (`mzlab_core::zipread`): the mass-spectrometry files of a `.zip` are read through JS callbacks and written to OPFS.
A `.wasm` of its own, fetched by the page when a `.zip` is dropped (`mzlab/web/zip-worker.js`).
Area file: `docs/agenti/zip-open.md`.
