Read docs/coda/BRIEF.md.

# MASSCAL-CLI: A CLI route for the background mass check

**Goal.** The background mass (lock mass) check that the site and the app answer through `masscal` gets a `mzlab-cli` route with the same bytes.

**Why.** `CLAUDE.md`: a function without a CLI route is incomplete. `docs/agenti/parity.md` lists it as site yes, app `rpc.rs`, CLI "-".

**Read first.** `docs/agenti/parity.md` (page-engine table), `docs/agenti/qc-mass.md`, `docs/agenti/cli-agenti.md`, `docs/agenti/cli-catalog.md` (how to add a command inside the byte cap); `crates/mzlab-desktop/src/rpc_masscal.rs`, `crates/mzlab-core/src/mzcal.rs`, `mzcal_routes.rs`, `crates/mzlab-desktop/tests/parity_masscal.rs`.

**Evidence.** Found by AUDIT-B on `origin/main` fef1f149; re-check every line before coding.
- `docs/agenti/parity.md`: "Background mass (`masscal`) | yes | `rpc.rs` | - | `parity_masscal.rs`".
- The same table has a second gap: "Instrument log of a `.raw` (`natregistro`, `/api/registro`) | `thermo` module | `rpc_nat.rs` | - (no command)".
- The compact `commands --json` is 32,988 B of 33,000 B: a new entry does not fit as the catalog stands.

**Done means.** 1. First find the room: per `cli-catalog.md`, share or derive what the new entry repeats, or make it an option of an existing command if that is the honest place (`commands --find "lock mass"` and `"mass calibration"` must reach it; test it as `find_tests.rs` does). Never raise the cap; if no room can be found, say so in the PR body, keep the row with `needs owner decision: catalog room`, and stop. 2. The route calls the same core function as `rpc_masscal.rs`; `--json` with a schema, exit codes pinned, data on stdout. 3. `parity_masscal.rs` gets the CLI leg, byte for byte with the app and the `.wasm`. 4. `parity.md` updated. 5. Name the instrument-log gap as a follow-up row (`RAW-LOG-CLI`) with its prompt. Guards not raised: compact `commands --json` < 33,000 B (32,988 B today, 12 B of room), docs <= 25,600 B, `.wasm` caps per `docs/agenti/wasm-caps.md` (`rotte` does not grow); module bytes before and after in the PR body.

**Out of scope.** The `qc.mass_accuracy` step; changing the check itself.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
