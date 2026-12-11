Read docs/coda/BRIEF.md.

# SEARCH-ROUTE-CLI: the search box answer as one engine route and one CLI command

**Goal.** Today `mzlab/web/ricerca.js` composes the answer of the search box in JS: it calls `api/ricerca` (`mz-match/1`), `api/formula`, `api/ion_pattern`, the name search of #4352 and the feature-table match (`ricTableHits`, 5 ppm / ±0.5 / ±0.1 min written in JS). An agent cannot ask the same question, and the tolerances live in JS. Move the composition into ONE Rust route `search/1` (`crates/mzlab-core/src/search*.rs`, files ≤ 500 lines): input `{text, hr, polarity, table?: [{id, mz, rt}], files?: [{id, polarity, rt_range}]}`, output `{text, kind, groups: [{id, rows: [{kind, label_key, values{...}, action{verb, args}}]}], params{tol_ppm, tol_mda, tol_rt}}`. Rows carry data and an action verb (`xic`, `go_rt`, `profile`, `open_tab`, `link`), never HTML. `ricerca.js` only renders rows and maps verbs to page calls.

**Examples (invented values).** `305.1234` -> loss/adduct/contaminant rows + jump + table rows; `C9H8O4-H` -> ion row with m/z + pattern; `feature 12` -> one table row. Same groups as today, same order.

**Where.** Route in native and `.wasm` (check `docs/agenti/wasm-caps.md`: pick a module with room, not `rotte`); CLI `mzlab-cli search TEXT [--hr] [--pol +|-] [--table FILE] --json` (exit 0 rows, 2 nothing read), listed in `docs/agenti/cli-agenti.md`, `cli-catalog.md`, `related.rs` words (`what is this number`, `search box`). Keep the catalog guard: short usage line. Tolerances become `--set` parameters printed in `params`.

**Read first.** `mzlab/web/ricerca.js`, `mzlab/web/paletta.js`, `crates/mzlab-core/src/search.rs`, `docs/agenti/cli-agenti.md`, the TEXT-READ-CORE result (`text-read.md`) if merged: use `read/1` for the kind instead of `ricClassify`.

**Done means.** Byte-for-byte parity test site/app/CLI on ≥ 25 invented queries (with and without a table); `ricerca.js` shrinks (no tolerance or match logic left); the e2e of the search box pass unchanged; cost estimate in the PR (wasm bytes before/after).

**Out of scope.** New kinds of query (the other SEARCH-* rows add them on top of this route).

**Follow-ups.** Closing step of the brief.
