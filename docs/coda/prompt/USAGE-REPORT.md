Read docs/coda/BRIEF.md.

# USAGE-REPORT: Weekly table of where users lose time

**Goal.** `tools/uso_report.py` reads the anonymous usage data of `USAGE-STATS` from the Cloudflare Analytics Engine SQL API and writes a short Markdown report the owner can read in two minutes.

**Read first.** `docs/studies/USAGE_STATS_STUDY.md`, `docs/schemi/usage-1.json`, `tools/usage-worker/`.

**Build.**
1. Read-only API token as an environment variable (`MZLAB_USAGE_TOKEN`), never in the repo; account id likewise. Without them the tool exits with a distinct code and says which is missing.
2. Report sections: slowest steps (median and 90th percentile) by format and size bucket; waits over 2 s by what was awaited; repeated actions and quick undo; errors by `diag.cause.*` key; loads cancelled; site vs app; versions in use. Counts below 20 are shown as "<20".
3. `--json` with stable keys and `--since`/`--until`; a test runs the formatter on a canned SQL answer (synthetic, no network).
4. A scheduled GitHub Action (weekly) that writes the report as a workflow summary, only if the secret exists; it never commits data.

**Done means.** The formatter test passes; the owner gets one table a week; each clear finding becomes a GitHub issue or checklist item (`docs/coda/BRIEF.md`, closing step).

**Out of scope.** Collecting data (`USAGE-STATS`), dashboards hosted anywhere.

**Follow-ups.** Closing step of the brief.
