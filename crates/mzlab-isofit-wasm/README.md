# mzlab-isofit-wasm

wasm-bindgen bridge of `iso-fit` (`mzlab_core::isofit`, docs/agenti/isotope-fit.md): the isotope pattern of a formula against the points of one measured
spectrum, stick by stick, as `iso-fit/1`, its CSV table, its `.xlsx` workbook, its SVG figure, or a batch of formulas and spectra (`iso-fit-batch/1`).
The bytes of `mzlab-cli ion fit` and of the app's `isofit` op. A `.wasm` of its own (it left the libraries module, which had no room for the
workbook, the figure and the batch): fetched by `mzlab/web/libreria-worker.js` (`load("isofit")`) on the first comparison only.
Errors are JSON `{"error_key","params"}` strings.
