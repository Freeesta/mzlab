Read docs/coda/BRIEF.md.

# APP-ENGINE-WASM-GAP: the app's peak measures must not need the site's engine module

**Goal.** In a desktop app that has never been online, peak labels, peak quality, the flat-window and spectrum background and "Export my data" work as on the site. Today they need a file the binary does not carry.

**Why.** Engine audit (`docs/studies/ENGINE_AUDIT_2026_12.md`, 3.1). `desktop.yml` builds the page with `wasm-lib` only. `mzlab/web/qualita.js` (`window.QUALITA`: `labels`, `fondo`, `fondoFront`, `flatWindow`, peak quality; worker `peaks-worker.js`) and `esporta-dati.js` (`esporta-dati-worker.js`) compile `static/wasm/mzlab_wasm_bg.wasm` with no `MZLAB_DESKTOP` branch. Missing file: every call resolves to null and the page shows empty cells, with no error. After the first page update the file is there, because the updater downloads every site module (`diff` in `crates/mzlab-desktop/src/update.rs`). The owner wants the app installed from a USB stick on PCs without internet.

**Read first.** `docs/agenti/rust-desktop.md`, `rust-desktop-update.md`, `mzlab/web/qualita.js`, `peaks-worker.js`, `esporta-dati.js`, `valida-mzml.js` (an app branch done right: `rpc`), `crates/mzlab-desktop/src/rpc_lr.rs`, `crates/mzlab-desktop/tests/e2e_smoke.py`, `tests/e2e_shim.py`.

**Scope.**
- First prove it: a step in `e2e_shim.py` (page of the app, no site modules) that opens the synthetic LR file and asserts a peak label and a quality cell are filled. Expect it red on main; if it is green, write why in the PR body and stop (then only `APP-UPDATE-SKIP-WASM` is left).
- List every page script that loads a site module without an app branch: `grep -rn 'wasm' mzlab/web --include=*.js` outside `rust-worker.js` and its imports, checked one by one. Put the table in `rust-desktop.md`.
- For each, a native route of `rpc` that calls the same `mzlab-core` function the `.wasm` export calls, and the `MZLAB_DESKTOP` branch in the page script. Same bytes: a parity test per route (the answer of the route equals the function's, as `normative_tests.rs` does).
- A guard test: a page script that fetches under `static/wasm`, `static/wasm-feat` or `static/wasm-lettori` and has no `MZLAB_DESKTOP` branch fails, with a short allow-list for `rust-worker.js` and the workers only the site starts.

**Done means.** The new `e2e_shim.py` steps green without any site module; parity tests green; `python3 tools/pre_pr.py` green. The CLI already serves these functions: name the commands in the PR body.

**Out of scope.** The updater (`APP-UPDATE-SKIP-WASM`); library search in native code.

**Follow-ups.** Closing step of the brief.
