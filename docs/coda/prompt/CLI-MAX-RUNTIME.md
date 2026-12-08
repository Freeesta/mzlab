Read docs/coda/BRIEF.md.

# CLI-MAX-RUNTIME: stop a long CLI run after a maximum time

**Goal.** `--max-runtime DURATION` (`90s`, `20m`, `2h`) on `flow run` and on the other commands that loop over many files (find them in `commands/1`): the run stops cleanly at the first step or file boundary after the limit, keeps everything finished, and a rerun resumes from the cache.

**Why.** An agent or a script must know a run ends. mzmine 4.11 added `--max-runtime` for headless batches. mzLab has none; the folder cache already resumes a killed run (`docs/agenti/cli-flow.md`, Resume).

**Read first.** `docs/agenti/cli-flow.md`, `docs/agenti/cli-agenti.md`, `crates/mzlab-cli/src/flow_run.rs`, `crates/mzlab-cli/src/exit.rs`, `docs/agenti/cli-catalog.md`.

**Scope.**
- A new exit code `TIMEOUT` (next free number) in `exit.rs`, with its `err.cli.timeout` key and context line (elapsed, limit, steps done, steps left); pinned in a test.
- `flowrun/1` (and the JSON of the other commands) gets `stopped: {reason: "max_runtime", limit_s, elapsed_s, done, left}` only when the flag stopped it; without the flag the bytes are unchanged.
- Never cut inside a step: outputs are whole or absent; the index is saved as today.
- A rerun with the same plan resumes; `--dry-run` reports what a run would still do.
- Tests use a fake clock (inject the time source), never sleep.
- Catalog: one shared flag line; guards never raised.

**Done means.** Exit code and JSON pinned; resume test (stop after step 1, rerun finishes, same `prov.json` as one uninterrupted run); `commands --find "time limit" --json` finds it. `python3 tools/pre_pr.py` green.

**Out of scope.** Site and app runs (they have Stop); per-step timeouts.

**Follow-ups.** Closing step of the brief.
