Read docs/coda/BRIEF.md.

# BIG-ANSWERS: `flow steps --json` 194 KB, `llm tools` 172 KB, `trace chrom` of an SR

**Goal.** No answer is larger than an agent needs: a point cap on every trace and a compact form pointed to.

**Why.** Parked finding of the CLI agent audit (PR #3879, `origin/main` 5c74fbf, synthetic data); re-check on the current `main` first. `trace chrom` of one SRM channel: 287 KB, 19,995 points; `--n` thins analog traces only, `--rt A,B` is the only other limit. `flow steps --json` and `llm tools` have compact forms that the docs name.

**Read first.** `crates/mzlab-cli/src/trace_cmd.rs`; `docs/agenti/cli-agenti.md`.

**Done means.** `--n` applies to every trace and the answer logs the thinning (points kept and dropped); the help of the big commands points to the compact form; tests pin the sizes. `python3 tools/controlla_coda.py` and `python3 tools/pre_pr.py` green.

**Out of scope.** Anything outside this finding.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body.
