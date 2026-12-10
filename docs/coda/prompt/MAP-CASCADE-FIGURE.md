Read docs/coda/BRIEF.md.

# MAP-CASCADE-FIGURE

**Goal.** `mzlab-cli trace cascade FILE --figure PATH` writes the ridgeline of the map cascade as SVG or PNG, with the same bytes as the site's PNG.

**Why.** The cascade (PR 4508) draws its figure in JS (`mappa-cascade.js`); the CLI gives only the JSON. A figure from the CLI is needed like `raw profile` has, and the drawing belongs in Rust (all logic in Rust, parity site/app/CLI).

**Read first.** `crates/mzlab-cli/src/cmd/cascade_cmd.rs`, `mzlab/web/mappa-cascade.js`, `crates/mzlab-cli/src/cmd/mapview.rs`, `docs/agenti/cli.md`, how `raw profile` writes its figure.

**Scope.**
- Move the drawing from `mappa-cascade.js` to Rust; the site and the app call the same route, the CLI writes the file with `--figure`.
- Same bytes for site PNG, app and CLI; `--json` answer names the written path.
- Needs the cascade route (PR 4508) merged on main.

**Done means.** A parity test of the figure bytes (app, wasm, CLI); e2e of the cascade modal unchanged; `python3 tools/pre_pr.py` green.

**Out of scope.** Cascade of a difference map (A minus B), a separate row.

**Follow-ups.** Closing step of the brief.
