Read docs/coda/BRIEF.md.

# RT-DRIFT-CURVE: name loess or ransac when the drift is not a steady offset

**Goal.** When the shifts of the anchors of a file change along the run (the spread of `drift.files[].min` to `max` is wide against its `median`), `estimate` proposes `rt_warp=loess` (or `ransac` when anchors disagree) with the evidence, instead of only `piecewise`.

**Why.** `piecewise` is the one value the first proposal names; `features.align` also offers `loess` and `ransac` (`crates/mzlab-feat/src/rtwarp.rs`).

**Read first.** `docs/agenti/estimate.md` (RT drift), `crates/mzlab-core/src/estimates_drift.rs`, `crates/mzlab-feat/src/rtwarp.rs`. Start with `grep -n 'rt_warp' docs/agenti/INDICE.md`.

**Already on main (check, then code).** `drift.files[]` has `median`, `min`, `max`, `anchors`, `rivals` per file; `params` carries `rt_warp=piecewise` for `features.union` and `features.align`; `features.union` only offers `off` and `piecewise`.

**Done means.** 1. A rule with its numbers printed (which spread, which share of rivals) and logged in `choices`; `features.union` keeps `piecewise`. 2. Synthetic files whose drift grows along the run. 3. Schema regenerated. Parity site=app=CLI; `rotte` must not grow over the brief's rule (the route is in it).

**Out of scope.** Applying the warp.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
