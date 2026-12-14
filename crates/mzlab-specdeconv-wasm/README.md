# mzlab-specdeconv-wasm

wasm-bindgen bridge of `spectrum get --deconvolve`: `spec-deconv/1` (`mzlab_core::specdeconv::deconvolve_text`, `docs/agenti/spectrum-deconv.md`), which the app's `specdeconv` op answers too.
A `.wasm` of its own (`specdeconv`), loaded on the first deconvolution by `mzlab/web/libreria-worker.js`. Errors are JSON `{"error_key","params"}` strings.
