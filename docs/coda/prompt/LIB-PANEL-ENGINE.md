Read docs/coda/BRIEF.md.

# LIB-PANEL-ENGINE: Move the library tab's search to the Rust multi-library engine

**Goal.** The «Libraries» tab of the info bar searches through `libreria-worker.js` (`runSearch`: one `identity` per library, merge and sort in JS) and groups the candidates by the first InChIKey block in `ident-pannello.js`. Move both to the engine that already exists for this: `libset.rs` (shared accumulators, duplicate groups) and `matchres.rs` (`libmatch/1`, compounds with their spectra), exposed by `mzlab-lib-wasm` and by a CLI route, so the tab only draws.

**Why.** CLAUDE.md: all logic in Rust, parity site/app/CLI, every function usable from the CLI by agents. Today only the `mzlab-lib` tests call `libset` and `matchres`.

**Read first.** `docs/agenti/spectral-match.md`, `mzlab/web/ident-pannello.js` (the «Libraries» tab after the redesign chosen by the owner on 11 Dec 2026), `mzlab/web/libreria-worker.js`. `crates/mzlab-lib/src/{libset,matchres}.rs`, `docs/schemi/libmatch-1.json`, `docs/agenti/cli-agenti.md`.

**Done means.** 1. One wasm call returns `libmatch/1` for the libraries that are on; the tab draws `compounds[]` (best spectrum first, `spectra[]` behind the ×N badge) with entropy and cosine as today. 2. A CLI route (e.g. `spectrum match FILE --lib DIR --scan ID --json`) gives the same document byte for byte (parity test, synthetic libraries). 3. Listed in the agent catalogs. 4. Module caps only from the CI line. 5. e2e `e2e_ident_librerie.py` unchanged in what it checks.

**Out of scope.** New scores, analog mode (LIB-ANALOG-MODE).

**Follow-ups.** Closing step of the brief.
