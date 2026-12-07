# mzlab-manions-wasm

wasm-bindgen bridge of the ion scale of the integrations table (`mzlab_core::manint::table_text_ions`, the same as `mzlab-cli peak table --ions`): the `manual_table` of `rotte` with the ion columns after the others.
A `.wasm` of its own (`manions`) so that `rotte` never links the ion code; loaded on the first request by `mzlab/web/rust-manions.js`. Errors are "E" + JSON, as in `rotte`.
