Read docs/coda/BRIEF.md.

# RUN-DIGEST: two equal runs differ by `ms` in `prov.json`, `report.json`, `flowrun/

**Goal.** One digest of the outputs of a run says whether two runs are equal.

**Why.** Parked finding of the CLI agent audit (PR #3879, `origin/main` 5c74fbf, synthetic data); re-check on the current `main` first. `prov.json`, `report.json` and `flowrun/1` carry `ms`, so identical runs differ; the tables are byte-identical but no value says so.

**Read first.** `docs/agenti/cli.md` flow section; `crates/mzlab-cli/src/flow_cache.rs`.

**Done means.** A `digest` key (SHA-256 of the output bytes, without timings) in `flowrun/1`, additive and opt-in if bytes change; `flow verify` compares it; schema regenerated; site parity. `python3 tools/controlla_coda.py` and `python3 tools/pre_pr.py` green.

**Out of scope.** Anything outside this finding.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body.
