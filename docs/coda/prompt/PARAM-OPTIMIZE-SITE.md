Read docs/coda/BRIEF.md.

# PARAM-OPTIMIZE-SITE: «Try variants» in the estimate panel

**Goal.** PR 4317 added `estimate --optimize` (`estimate-opt/1`) in the CLI only. Add the button «Try variants» to the estimate panel of the site and app with the same engine route and a byte parity test, the grid and scores shown so the user picks.

**Read first.** `docs/agenti/estimate.md`, the merged PR 4317, `.claude/rules/frontend.md`.

**Done means.** parity test site, app, CLI; e2e on a synthetic file; `.wasm` growth inside the per-PR rule. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
