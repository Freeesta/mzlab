Read docs/coda/BRIEF.md.

# SEARCH-MS2-FORMULA: formulas in the MS2 fragment search

**Goal.** `frag C7H7+` and `nl CO2` in the search box and `raw ms2 find --product/--loss` accept formulas, read by the common reader `read/1`, and send numbers to `op=find`.

**Scope.** Resolve the formula words to numbers with the reader in the page and in the CLI, the same numbers in both. Never add the formula parser to the `rawms2` module; keep it under its `.wasm` cap.

**Read first.** `docs/agenti/raw-ms2.md` (`find`), `docs/agenti/text-read.md`, `ricerca-frammento.js`, `crates/mzlab-cli/src/raw_ms2_cmd.rs`.

**Done means.** A parity test site = CLI on 6 queries. `python3 tools/pre_pr.py` green.

**Out of scope.** The engine route.

**Follow-ups.** Closing step of the brief.
