Read docs/coda/BRIEF.md.

# ERR-REPORT-CLI: the voluntary error report for agents

**Goal.** PR 4550 adds the voluntary «Send report» of the error box with the text shown first. Add an opt-in `mzlab-cli report` that prints the same anonymous text for an agent to paste or send; it sends nothing by itself.

**Read first.** PR 4550, the report text builder it adds, `docs/agenti/cli-agenti.md`.

**Done means.** The text is byte-identical to the site and app text; `--json`, stable keys, exit codes, catalog guard (32,000 B) still passes; nothing is sent over the network. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
