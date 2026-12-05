Read docs/coda/BRIEF.md.

# RAW-LOG-CLI: A CLI route for the instrument log of a `.raw`

**Goal.** One series of the instrument log of a Thermo `.raw` (`status:...`, `trailer:...`), which the site (`registroDi` of the `thermo` module, `rust-nativo.js`) and the app (`natregistro`, `rpc_nat.rs`) answer, gets a `mzlab-cli` route with the same bytes.

**Why.** `CLAUDE.md`: a function without a CLI route is incomplete. `docs/agenti/parity.md` lists "Instrument log of a `.raw`" with CLI "- (no command; the CLI's `method/1` lists the series)". Named as a follow-up by MASSCAL-CLI.

**Read first.** `docs/agenti/parity.md` (page-engine table), `docs/agenti/cli-agenti.md`, `docs/agenti/cli-catalog.md` (how to add a command inside the byte cap); `crates/mzlab-desktop/src/rpc_nat.rs`, `crates/mzlab-desktop/tests/natregistry.rs`, `crates/mzlab-cli/src/raw_masscal_cmd.rs` (a recent one-file `raw` command with its parity legs).

**Done means.** 1. The honest place first: an option of `file method` (which already lists the series) or a new `raw` command; `commands --find "instrument log"` and `"pressure trace"` reach it (test as `catalog/find_offset_tests.rs`). 2. The route calls the same function as `rpc_nat.rs`; `--json` with a schema, exit codes pinned, data on stdout. 3. `natregistry.rs` gets the CLI leg byte for byte with the app; the site leg is a Node test over the `thermo` `.wasm` (pattern: `tests/test_masscal_wasm.py`). The synthetic `.raw` has no status log: go through the TIC and the error of an absent series, as the app test does. 4. `parity.md` updated. Guards not raised: compact `commands --json` < 34,000 B, docs <= 25,600 B, `.wasm` caps per `docs/agenti/wasm-caps.md`; module bytes before and after in the PR body.

**Out of scope.** Changing what the log reader returns.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
