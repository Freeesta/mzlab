Read docs/coda/BRIEF.md.

# RT-WARP-REPORT

**Goal.** The RT correction reports the number of anchors found per file and a warning key (`warn.feat.rtwarp.noAnchors`, in `lang/`) when it is off for lack of anchors (`rtwarp::map_from_table`, `RtMap::n_anchors`), in `flow run` stderr and the step result, same in site, app and CLI. Count the presence of an anchor over the non-blank files only (the sample kinds must reach `rtmap::anchors`).

**Read first.** `rtwarp::map_from_table`, `RtMap::n_anchors`, `rtmap::anchors`.

**Done means.** A synthetic batch of 12 files with 4 blanks, heights near 3e5: anchors found, drift corrected, byte parity.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Reference the issue and list this ID in the PR as described in the brief. Track concrete follow-ups in GitHub Issues.
