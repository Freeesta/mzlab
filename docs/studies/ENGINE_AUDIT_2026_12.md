# External engine audit, checked against main (December 2026)

A review written by an outside AI from a read-only clone of v1.0.1: the Cargo graph, the site's `.wasm` modules, the desktop app and the core algorithms, with eight proposed interventions. Each claim was checked on `origin/main` (code read; "measured" = built or run here, 4 vCPU, synthetic data). The report itself is not in the repository.

Verdicts: **confirmed** (code or measure shows it), **known** (confirmed and already written in `docs/`), **design** (a documented choice), **overstated** (the fact is right, the gain is not), **wrong**.

## 1. Cargo graph
- 1.1 Thermo reader in modules that never read a `.raw`: **confirmed**. 23 crates took `mzlab-core` with its defaults, so `opentfraw` and `openmassspec-core` were compiled for 17 site modules. Measured on `flowcal` and `normative` (raw cargo output, before `wasm-bindgen`): 356,778 -> 356,346 B and 449,199 -> 447,853 B, build of the pair 105 s -> 91 s (CPU 202 s -> 162 s). The linker already dropped almost all of the dead code, so the gain is build time, not bytes. Fixed with this study: those crates name the three other default features and leave `thermo` to the CLI, the app and the readers.
- 1.2 Two deflate backends: **confirmed, no effect on the product**. `openmassspec-core` asks `flate2` for its default backend, so `miniz_oxide` is compiled beside `zlib-rs`; `flate2` uses `zlib-rs` when both are on and the link drops the other. It belongs to the vendored reader (`vendor/opentfraw`).
- 1.3 `mzlab-chem` (with `sci-form`, `nalgebra`) linked in the CLI and the app: **design**. Both serve `reatt/1` and the 3D routes natively (parity rule).
- 1.4 Two HTTP stacks in the app (`ureq` for the pages, `reqwest` under the Tauri updater): **confirmed**, not measured. Dropping one means writing the updater transport by hand; not queued.

## 2. Site modules
- 2.1 `cdylib` + `rlib` turns LTO off: **known** (`wasm-potential.md`, "Link with real LTO"): measured there, not adopted because the XIC from the HR index got 9-27 % slower.
- 2.2 The 32 MiB of initial memory of every module: **overstated**. It is address space; the browser commits a page when it is written. The claim of 256-350 MiB held by idle modules was not measured by the report and does not follow.
- 2.2 The lazy `raw*` modules open the `.mzidx` again on every request (`Index::open` in `open` of `mzlab-rawxic-wasm` and its siblings): **confirmed** by reading, cost not measured. Queued: `RAW-SIDECAR-INDEX`.
- 2.3 Lazy modules fetched whole, hashed, then compiled: **design** (the SHA-256 of `wasm-feat/manifest.json` is checked before the bytes run).
- 2.4 `lang/en/*.js` and the single scripts left beside their bundles: not checked further; a file the page does not fetch costs bytes on the host only.

## 3. Desktop app
- 3.1 "The app downloads the site's 56 `.wasm` at the first page update and never uses them": the download is **confirmed** (`diff` in `update.rs` leaves out only the three `NATIVE` files, and the binary is built with `wasm-lib` only). "Never uses them" is **wrong**: `qualita.js` (peak measures, peak labels, flat and spectrum background: `window.QUALITA`) and `esporta-dati.js` have no app branch and load `static/wasm/mzlab_wasm_bg.wasm`. In a new or offline app that file is missing and every `QUALITA` call resolves to null; after the first page update it is there. Skipping the modules in the updater today would make that permanent. Queued in order: `APP-ENGINE-WASM-GAP`, then `APP-UPDATE-SKIP-WASM`.
- 3.2 Start-up packs carried in the binary and unused: **wrong on main** (`prepare.py` deletes them, the manifest leaves them out). The example files (66 MB of mzML before compression) are in the binary: **design**, the offline app opens them. No `strip` in `[profile.desktop]`: confirmed, size not measured.
- 3.3 Libraries searched by `mzlab-lib-wasm` in the app: **confirmed, design** (`desktop.yml` builds that module for the page on purpose); it is built without `wasm-opt` there. A native route is a feature, not queued here.
- 3.4 One thread per `mzlab://` request, one `Mutex` over the engine: **confirmed**; the app study measured 13 XIC under 1 ms and 27 maps in 0.27 s, so it is not where the time goes.

## 4. Core algorithms
- 4.1 `compose`, "branch and bound on the grid gives 10-50x": **wrong**. Measured (200 m/z from 150 to 890, default elements, 5 ppm): 3.06 s without and 3.11 s with the prefix cut, same bytes. A row over the ion mass already costs one comparison; the time is the carbon loop of each remaining row (about 17 carbons, three hydrogen counts each). Checking only the nearest hydrogen count under 0.25 Da gave 2.59 s (-15 %). Queued with a better plan: `COMP-GRID-INNER`.
- 4.2 Centroids: the two sorts per noise block are **confirmed** (callgrind: 35 % of a scan in `sortc::by` for `median`). Fixed with this study by selection (`rank` in `centroids/smooth.rs`): 1.187 s -> 0.98 s for 50 scans of 200,000 points, same bits. The sliding background is already incremental. `params_of` decodes every spectrum to keep at most 64: **confirmed**, queued as `CENTROID-SAMPLE-DECODE`. The `pow` per noise maximum and the Savitzky-Golay bounds test: under 12 % together, not done.
- 4.3 `entropy_similarity` allocates per pair: **confirmed, no effect**. Its only caller is the MSn graph (`msngraph/search.rs`, a handful of spectra); library search runs the FLASH code of `mzlab-lib`.
- 4.4 `unbase64` allocates per array: confirmed by reading, not measured. `penalty_band` rebuilt in every AsLS iteration: **wrong** (built once before the loop, `signal.rs`).
