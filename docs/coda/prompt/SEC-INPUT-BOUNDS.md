Read docs/coda/BRIEF.md.

# SEC-INPUT-BOUNDS: counts and sizes a file or the page declares are checked before they size anything

**Goal.** Two small gaps of the security check of 9 Dec 2026. (1) S5: `crates/mzlab-core/src/agilent_ext/datams.rs` reserves memory from counts read out of `MSScan.bin` / `MSPeak.bin` headers (one ~63 MB spike in the mutation harness); check the declared counts against `Limits` (`crates/mzlab-core/src/readers.rs`, `ok_entries`) before reserving, as the other readers do. (2) `upload_chunk` in `crates/mzlab-desktop/src/rpc.rs` does `set_len(total)` with a `total` the page sends: refuse a `total` over the desktop budget of `Limits::desktop()` and a `total` that changes between pieces of the same name.

**Read first.** `docs/agenti/study-security.md` (S5, "Clean areas"), `reader_mutations.rs` in `crates/mzlab-lettori/tests/`, `fuzz/fuzz_targets/lettori_agilent.rs`.

**Done means.** a crafted header with a huge count is refused with the reader's existing `err.*` key and no allocation over the budget (test by a synthetic `.D`, `tools/agilent_sintetico.py`); an upload with a huge total is refused. Parity: the reader is shared by site, app and CLI. `python3 tools/pre_pr.py` green.

**Out of scope.** New readers' limits (covered by the weekly `fuzz.yml`).

**Follow-ups.** Closing step of the brief.
