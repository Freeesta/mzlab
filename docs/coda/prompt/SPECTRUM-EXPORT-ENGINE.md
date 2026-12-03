Read docs/coda/BRIEF.md.

# SPECTRUM-EXPORT-ENGINE: the spectrum-panel exports written by the engine

**Goal.** The files the spectrum panel downloads (MGF, MSP, MassBank record, SIRIUS `.ms`) are written by the Rust engine, and the CLI writes the same bytes from the same spectrum.

**Why.** Audit C, rule "all logic in Rust" and parity (every export exists in the site, the app and the CLI with a byte-for-byte test), on origin/main `fef1f149`. These files are formatted, rounded and partly computed in JavaScript:
- `mzlab/web/workflow.js:253-276` `blocksMgf`, `:282-304` `blocksMsp`: `RTINSECONDS` as `(rt*60).toFixed(2)`, m/z `toFixed(5)`, `PRECURSORTYPE` assumed `[M+H]+` / `[M-H]-`. Test: `tests_e2e/e2e_workflow.py` only (page against itself).
- `mzlab/web/fair.js:55-80` `record()`: MassBank 2.x text, m/z `toFixed(4)`, relative intensity `Math.max(1, Math.round(999*y/top))`, `CH$EXACT_MASS` from the vendored OpenChemLib (`:107-110`), not from the engine; `:49` precursor mismatch in ppm; `:11` adduct shifts typed with 6 decimals (`[M+Na]+` 22.989218 against 22.989220702 from `crates/mzlab-core/src/elements.rs`).
- `mzlab/web/fair.js:82-95` `siriusMs()`: a second writer of the format `crates/mzlab-feat/src/attributio/export/sirius.rs` and `crates/mzlab-feat/src/export_ms.rs` already write; no test compares them.
- Entry points: `mzlab/web/fair-azioni.js:2-11` (download menu), `workflow.js` export buttons.

**Read first.** `grep -n 'export\|MGF\|SIRIUS' docs/agenti/INDICE.md` and the one area file that owns the spectrum-panel export; the lines above; `crates/mzlab-feat/src/export_ms.rs` head; `docs/agenti/cli-agenti.md`.

**Done means.**
- One Rust writer per format, taking the spectrum (m/z, intensity, precursor, polarity, adduct, CE, RT, names) as data; exact mass and adduct shifts from the engine tables; the adduct is the one the user chose, and an assumed one is written in the file's comment or log line, never silently.
- Site: the download entries call the engine (`.wasm`); `blocksMgf`, `blocksMsp`, `record`, `siriusMs` keep no formatting. `check()` warnings stay in the page as texts from `lang/` keys, their numbers from the engine.
- CLI: a route that writes each format from a file and a scan (or from a spectrum JSON), `--json` report, distinct exit codes, catalogs and schema regenerated; compact `commands --json` inside its guard (`tools/controlla.py`).
- Parity test site = app = CLI, byte for byte, per format, on a synthetic MS2 spectrum; the SIRIUS output equals the existing Rust writer on the same input. The files written before and after are compared in the PR body (every changed digit explained). The parity tests do not exist on `fef1f149`.
- Docs area file updated; `python3 tools/pre_pr.py` green; wasm caps and startup list `L` not raised.

**Out of scope.** The mzFinder table exports (`TP_Mine/js/28_untarget_export.js`, own row if confirmed), the feature-table exports of Flow, new formats.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
