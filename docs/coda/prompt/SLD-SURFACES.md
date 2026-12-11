Read docs/coda/BRIEF.md.

# SLD-SURFACES: show a Thermo sequence in the site, the app and the CLI

**Goal.** Once SLD-READ-CORE is merged, a user can open an `.sld` (drop it anywhere in the window, or `file open`) and read the table in a readable window: one line per row with vial, volumes, id, method, raw file name and data folder, plus the header. Same bytes everywhere.

**Read first.** `docs/studies/THERMO_SEQUENCE_METHOD_STUDY.md`, the area file written by SLD-READ-CORE, `docs/agenti/method.md` (Method window, `metodo-doc.js`), `docs/agenti/cli-agenti.md`, `docs/agenti/wasm-moduli` notes in `CLAUDE.md` rules (a new `.wasm` module needs the owner's yes: prefer a lazy op of an existing module).

**Do.**
- Site: read the file in the browser through the existing `.wasm` route (OPFS for large files), window texts through `lang/en` keys, i18n check green, a Playwright test on a synthetic `.sld`.
- App: the same op natively (`rpc_nat.rs` pattern), same JSON.
- CLI: `mzlab-cli file sequence FILE --json` (stable keys, exit codes pinned in a test, data on stdout, errors on stderr, schema, catalogs, discoverability: `related.rs` task words and `for-agents.md`).
- When a `.raw` listed in the sequence is opened next to it, link the two by file name (no automatic action, only a hint).
- Parity test site = app = CLI, byte for byte, failing (not skipping) in CI when the wasm tools are missing.

**Done means.** The three surfaces answer the same on a synthetic file; `.wasm` caps untouched or recorded as the rules say; `pre_pr.py` green.

**Out of scope.** Decoding new parts of the format (SLD-READ-CORE); writing an `.sld`.

**Needs first.** SLD-READ-CORE.

**Follow-ups.** Closing step of the brief.
