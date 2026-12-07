# mzlab-rolewords-wasm

wasm-bindgen bridge of the role words of a lab: the samples `model` op with a `roles` key (`mzlab_core::samples::model_route`), which `mzlab-cli sample table --role` and the app answer too.
A `.wasm` of its own (`rolewords`), loaded on the first `api/samples/model` request that carries `roles` (`mzlab/web/rust-rolewords.js`). Errors are JSON `{"error_key","params"}` strings.
