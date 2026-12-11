Read docs/coda/BRIEF.md.

# WIFF-WEB-EXTERNAL: every SCIEX `.wiff` read as binary on the site, no intermediate mzML

**Goal.** On the site only the 3200 QTRAP is read natively. Every other SCIEX file (4000-6500+ QTRAP, scheduled MRM, PIS, NL, MS3) takes the `variant` route: the module writes a whole `.mzML` into OPFS `conv/`, which is copied to `files/` and parsed again (`moduloToMzml` in `mzlab/web/shell.js`), costing 2-3x the OPFS space and losing the byte-range copy and index-ahead of `wiff-range-copy.md` and `wiff-sample-choice.md`. Make `sciex` an external reader like `thermo`.

**Why.** External audit of 10 Dec 2026, claim true on main: `famigliaEsterna` in `mzlab/web/lettore-esterno.js` returns only `"aperti"` and `"thermo"`; `sciex.wasm` already exports the session functions (`crates/mzlab-lettori-wasm/src/reading/session.rs`) that `ExternalReader` (`crates/mzlab-wasm/src/external.rs`) uses. Also true: the pair is parsed twice in two workers (`shell.js` around `wiffToMzml`), and `mzlab-wasm` carries a 3200-only copy of `ole` + `wiff`.

**Read first.** `docs/agenti/native-reading.md`, `wiff.md`, `wiff-variants.md`, `wasm-moduli.md` (a new module needs the owner's yes; this adds none), `lettore-esterno.js`, `lettori-famiglie.js`, `docs/agenti/wasm-caps.md`.

**Do.**
1. Add `sciex` to `famigliaEsterna` for a `.wiff` + `.wiff.scan` pair; keep the 3200 path until the new one is byte-identical.
2. Remove the `moduloToMzml` route for SCIEX; the probe stays only to refuse what neither reader can open.
3. Measure then decide (separate step, owner-visible numbers): dropping the 3200 copy of `ole` + `wiff` from `mzlab-wasm` (boot size) and `"rlib"` from `mzlab-lettori-wasm/Cargo.toml` (LTO of `sciex.wasm`); the cap changes only by the CI-measured size.

**Done means.** For each fixture of `tools/wiff_riferimento.py` (QTRAP variants) the `.mzidx` and downloaded mzML are identical to the old route; no `conv/` mzML in OPFS; range-copy and index-ahead active; e2e `tests_e2e/e2e_wiff.py` and `e2e_wiff_carico.py` green; OPFS bytes and time before and after in the PR; `pre_pr.py` green.

**Out of scope.** TOF reading (WIFF-TOF-READ); decoder speed (WIFF-SCAN-FAST).

**Follow-ups.** Closing step of the brief.
