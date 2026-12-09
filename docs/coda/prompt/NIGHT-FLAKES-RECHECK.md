Read docs/coda/BRIEF.md.

# NIGHT-FLAKES-RECHECK: re-check the night-only reds named in December

**Goal.** PRs 4225, 4242 and 4281 named reds seen only on the loaded night runners: E2E-LOAD-FLAKES (`e2e_wiff_carico`, `e2e_disegno_storage`, `e2e_asse`, `e2e_flow`, `e2e_apertura_pipeline`, `e2e_disegno_longtask`), OPEN-PBREAD-SHIFT (`e2e_apertura_fluida`), OPEN-NOTICE-SHIFT (`#unopen` pushes the work area down), SW-CACHE-FILL-NIGHT (`e2e_sw_versione`, `e2e_motore_recupero`). Read the last three night runs; for each still red, find and fix the cause (never loosen a test); list the ones gone.

**Read first.** `.claude/skills/night-triage/SKILL.md`, `docs/agenti/test.md`.

**Done means.** every name above marked fixed (PR), gone (run ids) or still open with the cause found. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
