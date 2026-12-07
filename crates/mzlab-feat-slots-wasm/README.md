# mzlab-feat-slots-wasm

wasm-bindgen bridge of `feature-slots/1` (`mzlab_feat::slots`): per slot of the feature view its state, evidence, source and the step that fills it.
A `.wasm` of its own (`slots`), fetched by `TP_Mine/js/36_feature_qc.js` on the first row whose Slots tab is opened. Errors are JSON `{"error_key","params"}` strings.
