Read docs/coda/BRIEF.md.

# AUDIT-ACTOR-LOG: Who made each choice in the run logs

**Goal.** The site op log (`logOp` `{op, t}`), the "by assistant" undo entries of Flow and the `decisions` record of `mzrun/2` carry `actor` (`user`, `auto`, `agent`), built in Rust and the same in site, app and CLI.

**Why.** mzflow study row 14 (`docs/studies/MZFLOW_STUDY.md` §5, §6) and `MZFLOW_SCREENS.md` §A (the log line with its actor).

**Read first.** `docs/agenti/mzrun.md` (`decisions`), `docs/agenti/llm.md` (`llmlog/1`, `llm` in `prov/1`), `mzlab/web/workflow.js` (`logOp`), `flow/lazy/flow-llm-tools.js`.

**Already on main (checked 4 Dec).** `tp.review` decisions carry `actor` (`tpdec/2`, `review/2`); the logs here have none.

**Done means.** 1. The field with a format version step. 2. Old files stay readable. 3. Byte parity test.

**Out of scope.** Rewriting old logs; `feature_decisions.csv` (AUDIT-ACTOR-CSV).

**Follow-ups.** Closing step of the brief: delete your row and this file; delete your id from the `needs first` cells; name each concrete follow-up in the PR body and add its row and prompt.
