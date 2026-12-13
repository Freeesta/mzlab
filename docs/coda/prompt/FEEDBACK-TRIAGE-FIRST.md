Read docs/coda/BRIEF.md.

# FEEDBACK-TRIAGE-FIRST: first triage round on the real issues

**Goal.** After `triage.yml` is on `main`: run it by hand once (Actions > triage > Run workflow), check that it creates the labels and the «Triage queue» issue, then work the listed issues as `docs/agenti/triage.md` says.

**Read first.** `docs/agenti/triage.md`, `tools/triage_queue.py`.

**Done means.** The run is green; every listed issue has a verdict comment and the label `triaged`; real bugs and accepted suggestions are queue rows with full prompts (in the PR body's `## Queue`).

**Out of scope.** Fixing the bugs found (they become their own rows).

**Follow-ups.** Closing step of the brief.
