Read docs/coda/BRIEF.md.

# RAW-MS2-FIND-FILES: `raw ms2 find` takes FILE...

**Goal.** `raw ms2 find` takes one file per call. Make it take `FILE...` like `raw xic`: one row set per file in `files`/`rows` (each row already tagged `file` and `sample`), `n_total` over all, a per-file error entry like `raw xic`, exit codes unchanged.

**Read first.** `crates/mzlab-cli/src/raw_ms2_cmd.rs` (`run_op`, `one`), `docs/agenti/raw-ms2.md`, `docs/agenti/raw-access.md` (multi-file shape of `raw xic`).

**Done means.** A parity test: the CLI over two synthetic files equals two single calls row by row; the compact catalog guard still passes (usage line `FILE...` only); the `raw-ms2/1` schema `maxItems` lifted for `find` only; `raw-ms2.md` updated.

**Out of scope.** The other ops of `raw ms2`.

**Follow-ups.** Closing step of the brief.
