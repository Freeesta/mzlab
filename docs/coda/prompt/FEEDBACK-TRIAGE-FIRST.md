Read docs/coda/BRIEF.md.

# FEEDBACK-TRIAGE-FIRST: first triage round on the real issues

**Goal.** After `triage.yml` is on `main`: run it by hand once (Actions > triage > Run workflow), check that it creates missing labels and lists pending issues in «Triage queue» when any exist, then work the listed issues as `docs/agenti/triage.md` says.

**Read first.** `docs/agenti/triage.md`, `tools/triage_queue.py`.

**Done means.** The run is green. An empty queue needs no issue. Otherwise every listed issue has a verdict comment and the label `triaged`; real bugs and accepted suggestions are queue rows with full prompts in the queue files and prompt directory under the audit exception.

**Out of scope.** Fixing the bugs found (they become their own rows).

**Follow-ups.** Write findings in the audit PR or a linked GitHub issue.
