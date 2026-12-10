Read docs/coda/BRIEF.md.

# APP-UPDATE-SKIP-WASM: the app's page update leaves out the site modules it never loads

**Goal.** A page update of the desktop app downloads only files the app reads. Today the first update downloads every `.wasm` module of the site (the engine, the readers, the mzFinder modules), which the native engine replaces.

**Why.** Engine audit (`docs/studies/ENGINE_AUDIT_2026_12.md`, 3.1). `diff` in `crates/mzlab-desktop/src/update.rs` leaves out only `NATIVE` (three files). The binary is built without `static/wasm/`, `static/wasm-feat/` and `static/wasm-lettori/` (`desktop.yml`), so every file there is "new", is downloaded, copied by every later update and hashed at every start (`validate_web`). Sum the sizes from `site/static/manifest.json` of a local `tools/prepara_sito.py` build and put the number in the PR body.

**Needs first.** `APP-ENGINE-WASM-GAP`: until it is merged the app really uses the downloaded engine module for peak labels and peak quality, and this task would break them.

**Read first.** `docs/agenti/rust-desktop-update.md`, `crates/mzlab-desktop/src/update.rs` (`NATIVE`, `diff`, `apply`, `validate_web`, `check.json`), `tests/update_*.rs`, `tools/build_site.py` (`write_manifest`), `tests/test_manifest_sito.py`, the `app-gate` job of `pages.yml`.

**Scope.**
- One rule in one place: a path under the three module folders is native-replaced. `diff` skips it, the built `web.next/` does not copy it from an older `web/`, `validate_web` does not expect it. `static/wasm-lib/` stays (the library worker loads it).
- An app already updated has those files on disk: the next update drops them; the previous-version folder (`web.prev/`) keeps working either way.
- Keep the site manifest as it is (older apps read it). No `desktop_min` bump unless a test shows an older binary breaks.
- Tests in `update_tests`: a remote manifest with module files gives a `diff` without them; an old `web/` holding them gives a `web.next/` without them; `check.json` still validates. The `app-gate` run stays green with the smaller download.

**Done means.** Tests above green, `python3 tools/pre_pr.py` green, bytes saved per update in the PR body. App-only: no `.wasm` or CLI leg (state it).

**Out of scope.** Shipping the examples outside the binary; the Tauri updater of the binary.

**Follow-ups.** Closing step of the brief.
