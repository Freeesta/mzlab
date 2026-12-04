# mzlab-rawms2-wasm

wasm-bindgen bridge of `api/rawms2` (`mzlab_core::rawms2`, docs/agenti/raw-access.md): the product-ion (MS2) scans of a sample by precursor, read from the
`.mzidx` in OPFS. `op=list` gives the precursors fragmented, `op=spectrum` the mean product spectrum of one precursor's scans with the losses named,
`op=xic` the product traces with the `raw xic` verdicts and the correlation to the precursor's MS1 trace. The members, summary and rows are the bytes of
`mzlab-cli raw ms2`. A `.wasm` of its own, next to `raw`, `rawxic` and `rawscan`: fetched by `mzlab/web/rust-raw.js` on the first `raw ms2` request only.
Errors are JSON `{"error_key","params"}` strings.
