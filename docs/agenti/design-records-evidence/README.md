# #5738 evidence: isolation chip in "What is it?"
Reference only. Do not merge this branch.

Build: site built with `tools/prepara_sito.py` from `a0a9f73b` (branch of PR 5874; same files as main `b26b4537` for the web code of this window). Synthetic data only: one synthetic Orbitrap-style DDA mzML and one invented MSP entry. Chromium 1243 via Playwright, device scale 1.

- `isolation-engine-answer-desktop-1440x900.png`: the real engine answer for the synthetic mzML (`api/rawchecks` returns no purity): "Isolation unknown".
- `isolation-chimeric-desktop-1440x900.png`, `isolation-chimeric-tablet-landscape-1180x820.png`, `isolation-chimeric-tablet-portrait-820x1180.png`: the route stubbed with purity 55 %, window assumed: amber chip "Precursor share 55 % · possible co-isolation" (stub: the synthetic mzML has no MS1 purity).

## After the label fix (#5879, PR from `claude/mirror-base-label` 25d9d087)
Same synthetic data and route stub, in `after/`. The base peak (120) keeps its label in both halves; "experimental" and the library name have their own rows; no label touches the m/z axis.
