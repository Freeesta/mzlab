Read docs/coda/BRIEF.md.

# TEXT-READ-CORE: one reader for every typed text (`read/1`)

**Goal.** Today at least five pieces of code guess what a typed text is, each its own way: `ricClassify` (`mzlab/web/ricerca.js`), `calcola.js` ("expression or formula"), `looksLikeSmiles` (`disegno-cerca.js`), the molecules search (`crates/mzlab-core/src/molecules/search.rs`: number / formula / text) and `elements::split_offset` + `formula_mz` (Extract ions). Add ONE reader in `mzlab-core` that takes a text plus a context and returns EVERY valid reading, ranked, never a single silent choice.

**Shape.** `read(text, ctx) -> read/1` JSON: `{"text", "readings": [{"kind", "score", ...kind fields}], "error"?}`. Context: `hr` (bool), `polarity` (+1/-1/0), `want` (list of kinds the field accepts). Kinds in this PR: `number`, `mz` (with optional tolerance: `305.12 5 ppm`, `305.12 ±0.01`), `rt` (`4.2 min`, `rt 4.2`), `range` (`250.8-251.5`, `rt 4-5`; same rule as `split_offset`: second larger = range), `expr` (arithmetic, the grammar of `calcola.js` incl. `Ans` passed in ctx, moved to Rust), `formula` (with an adduct of the 20 of `adduct_table.rs`, and the signed Da offset of `split_offset`), `smiles`, `inchi`. Names and commands are added by NAMES-ONE-SEARCH and COMMANDS-FUZZY (keep a slot). Ambiguities stay visible: `CCO` gives both `smiles` and `formula`; `co` gives `formula` C+O and Co. Errors name the bad part (`err.read.*` keys with the offending span).

**Where.** Rust in `mzlab-core` (new module, files ≤ 500 lines), route `api/read` in `.wasm` and native, CLI `mzlab-cli ion read TEXT [--hr] [--pol +|-] [--want K,...] --json` (exit 0 read, 2 nothing valid). Catalog guard 34,000 B is never raised: keep the usage line short. Parity test site/app/CLI (`parity_routes.rs`). Reuse `parse_formula`, `split_offset`, the adduct catalogue: do not write a new formula parser here.

**Read first.** `docs/agenti/xic-discard.md`, `docs/agenti/number-fields.md`, `docs/agenti/molecules.md`, `docs/agenti/cli-agenti.md`, `docs/agenti/cli-catalog.md`, `mzlab/web/ricerca.js`, `mzlab/web/calcola.js`.

**Done means.** Route, CLI and wasm give the same bytes on a table of ≥ 40 cases (invented values only); `docs/agenti/` gets a `text-read.md` row in INDICE with the ranking rule written down; no interface change yet.

**Out of scope.** Changing any field of the page (FIELDS-USE-READER), new formula syntax (FORMULA-GRAMMAR), names (NAMES-ONE-SEARCH), commands (COMMANDS-FUZZY).

**Follow-ups.** The PR body's `## Queue` lists this row to remove and any concrete follow-up.
