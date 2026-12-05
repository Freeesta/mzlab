# mzlab-rawcomp-wasm

wasm-bindgen bridge of `api/rawcomp` (`mzlab_core::rawcomp`, docs/agenti/raw-access.md): for every whole mass of a range, the correlation of its trace with
the trace of M over M's peak region, its apex shift, its net counts against the sides and every relation of the mass-difference table that fits, read from
the `.mzidx` in OPFS. The members and the `result` are the bytes of `mzlab-cli raw companions`. `companion_list` turns a `liste/1` text into the route's
`rel=`. A `.wasm` of its own, next to `raw`, `rawxic`, `rawscan` and `rawiso`: fetched by `mzlab/web/rust-raw.js` on the first `raw companions` request only.
Errors are JSON `{"error_key","params"}` strings.
