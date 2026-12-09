Read docs/coda/BRIEF.md.

# AGENT-BENCH-TASKS: Tasks with known answers to measure AI agents on the CLI

**Goal.** `tools/bench_agenti/`: 20-30 tasks for an AI agent that uses only `mzlab-cli` (find a TP, quantify a compound, flag a bad calibration point, build and replay a Flow), each with synthetic input (`tools/dati_sintetici.py`, `tools/valida/sintetici_identita.py`), the exact answer, and a scorer that reads the agent's `mzrun/2` record and output. A runner records model, prompt, commands, time and score per repeat.

**Why.** Paper B of `docs/studies/PUBLICATION_ROADMAP.md` stands only on a measurement. The protocol (tasks, scores, models, repeats) must be fixed before measuring.

**Read first.** `docs/agenti/for-agents.md`, `docs/agenti/cli-agenti.md`, `docs/agenti/mzrun.md`, `docs/studies/AGENT_USE_STUDY.md`, `.claude/skills/cli-audit/SKILL.md`.

**Done means.** 1. `AGENT_BENCH_PROTOCOL.md` (new, in `docs/studies/`) written first: tasks, scoring, at least three models from two vendors, five repeats. 2. Tasks and scorers tested without any model (a scripted agent that gets full marks). 3. The runner takes the model call as a plug-in; no API key in the repository. 4. Same records, same scores.

**Out of scope.** Running the measurement, comparing with mzmine.

**Follow-ups.** Closing step of the brief.
