Read docs/coda/BRIEF.md.

# THREADS-CORES-MEASURE: measure the thread pools on 8 or more cores

**Goal.** PR 4249 made the thread pools of the app and the CLI follow the cores and the memory budget, but nobody measured it on 8+ cores. Measure a 12-file synthetic index and `features`, before (parent commit of 4249) and after, on a machine with at least 8 cores (the owner's Mac through Remote Control, or a larger CI runner); revert the cap if the gain is under 20 %.

**Read first.** `docs/agenti/measurements-speed.md`, `crates/mzlab-core/src/budget_auto.rs`, `tools/measure_old_pc.py`.

**Done means.** one row in `measurements-speed.md` with the machine named; old-PC numbers unchanged. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
