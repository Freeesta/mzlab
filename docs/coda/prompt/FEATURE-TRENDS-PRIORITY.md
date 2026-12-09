Read docs/coda/BRIEF.md.

# FEATURE-TRENDS-PRIORITY: trend and priority of features across samples

**Goal.** Rank the rows of a feature table by how they change across ordered samples (time points or before/after a treatment): direction, size, monotonicity, a fit only when the points allow it, and a priority score that combines trend, intensity and identification level. Builds on `table compare` and `table.kinetic_class`; show the number of points behind each trend so few-point statistics are not over-read. Suited to TP studies. One of the ten proposals of the external HRMS audit (A) of December 2026 (`docs/studies/HRMS_AUDIT_2026_12.md`); owner's yes of 9 December 2026.

**Read first.** `docs/agenti/high-resolution-statistics.md`, `docs/agenti/kinetics-series.md`, `docs/agenti/levels.md`.

**Done means.** a step and CLI route with the score parts printed and `--set` weights; parity on a synthetic series (rising, falling, flat, noisy rows); the table view can sort by it. `python3 tools/pre_pr.py` green.

**Out of scope.** Applying the score as a filter by default.

**Follow-ups.** Closing step of the brief.
