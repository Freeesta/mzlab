# mzlab-rawprofile-wasm

wasm-bindgen bridge of `raw profile` (`mzlab_core::rawprofile`, docs/agenti/raw-profile.md): the `/api/rawxic` answers of the files of a series (one mass),
ordered by the times of a `samples/1` document, with the shape class of each series (absent, sporadic, flat, rise, decay, rise_fall, irregular) and the rule
that decided it. `quantity`, `shape_set`, `rows` and `series` are the bytes of `mzlab-cli raw profile`. A `.wasm` of its own, next to `rawxic`: fetched by
`mzlab/web/rust-raw.js` on the first `rawprofile` request only. Errors are JSON `{"error_key","params"}` strings.
