Read docs/coda/BRIEF.md.

# CLI-STDIN-DASH: `-` is no input anywhere (`flow check -`, `quant targets --targets -`:

**Goal.** `-` reads the standard input wherever one file is expected, and the catalog says so.

**Why.** Parked finding of the CLI agent audit (PR #3879, `origin/main` 5c74fbf, synthetic data); re-check on the current `main` first. `cat plan.json | flow check -`: exit 4 "-: No such file or directory"; `quant targets --targets -`: exit 4; no catalog entry declares `stdin` for them. `/dev/stdin` works but not on Windows.

**Read first.** `crates/mzlab-cli/src/argv.rs`; the readers of `flow check` and `quant targets`; `docs/agenti/cli-catalog.md` (`NAME|-`).

**Done means.** One shared reader for `-`; tests per command; the catalog declares `NAME|-` through its existing rule (no growth of the compact listing); the error names the path. `python3 tools/controlla_coda.py` and `python3 tools/pre_pr.py` green.

**Out of scope.** Anything outside this finding.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body.
