Read docs/coda/BRIEF.md.

# AUDIT-CLI-LOW: queue the parked S3 and S4 findings of the CLI agent audit

**Goal.** Each finding below is a row of `docs/coda/CODA.md` with its ready prompt, as soon as the queue has room (the file stays under 25,600 B). You write rows and prompts only.

**Why.** The audit of `mzlab-cli` as an agent (`origin/main` 5c74fbf, synthetic data) queued its five S1 and S2 packages; these were left out. The body of the PR that added this file holds command, output and exit code for each.
1. S3 `FLOW-CANCEL-KEEPS`: a cancelled `flow run` keeps nothing (`flow_cache.rs:196` saves the index at the end): 8 files, 1.8 GB, 12.6 s redone. After FLOW-RUN-LOCK.
2. S3 `PEAK-TABLE-ONE-CALL`: `peak table --auto` gives windows only, so one call is two; its JSON and `peak auto-lr` have no `schema`.
3. S3 `STATS-NOTHING-COMPARED`: `table.stats@1` ends `ok` with one unnamed group, no comparison, `anova.refused`, and no warning in `flowrun/1`.
4. S3 `CONVERT-DRYRUN-TRUTH`: `file convert --dry-run` says 6 mzML for a folder where 2 fail (no reader; `.wiff` without `.wiff.scan`); dry and real items differ in keys and path form; `params.message` is joined stderr. See CONVERT-FOLDER-MZML.
5. S3 `FIND-RUN-WORDS`: `commands --find` misses `flow record|verify|command` for "replay a run", exports for "excel", a worked plan for "make a plan"; `docs/recipes/` is not reachable from the binary; no call turns `llm params` into `--set` lines.
6. S3 `CATALOG-CAP-DRIFT`: compact `commands --json` is 33,172 B; `catalog_tests.rs:422` asserts 34,000 while the docs and prompts say 33,000 (a raised guard: needs the owner's word).
7. S4 `RUN-DIGEST`: `prov.json`, `report.json` and `flowrun/1` carry `ms`, so equal runs differ; no single digest compares two runs.
8. S4 `ROLE-KEY-WORDS`: `kind`, `type`, `role:` and `--roles` name one thing; `err.compare.selector` gives no grammar.
9. S4 `CLI-STDIN-DASH`: `-` is no input anywhere (`flow check -`, `quant targets --targets -`: exit 4); `/dev/stdin` works.
10. S4 `HELP-SIBLINGS`: `dad *`, `msn lib *`, `sample design *`, `llm tools|replay`, `file inventory|verify` share one help text; `sample table` refuses `--json` and has no `--out`.
11. S4, rule, needs the owner's word (saved keys): Italian in `flt.json` (`origine`, `tabella`) and in the keys `err.canali.unknown`, `error.grafo.smiles`.
12. S4 `BIG-ANSWERS`: `flow steps --json` 194 KB, `llm tools` 172 KB, `trace chrom` of an SRM channel 287 KB (`--n` thins analog traces only).
13. S4 `STEP-DOC-LINES`: 14 steps have no line in `cli-passi.md` (`import.raw`, `screen.suspects`, `report.methods`, ...: the list is in the PR body); the cli-audit skill names `cli.md`; `for-agents.md` plans use `features.detect@1`, the compact list has only version 2.

**Read first.** `docs/coda/CODA.md` (the rules above the table); `tools/controlla_coda.py` (header); the PR body.

**Done means.**
- One PR that touches `docs/coda/` only: each finding re-checked on the current `main` (a fixed one is dropped and named in the PR body), then one prompt and one row each, S3 first, notes of one short line.
- If the queue has no room for all, add them in the order above and keep this row and file with the shorter list.
- `python3 tools/controlla_coda.py` and `python3 tools/pre_pr.py` green.

**Out of scope.** Fixing any finding; product code, tests and workflows.

**Follow-ups.** Closing step of the brief: delete your row and this file when the list is empty; the new rows are the follow-ups.
