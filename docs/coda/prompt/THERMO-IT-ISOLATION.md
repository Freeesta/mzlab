Read docs/coda/BRIEF.md.

# THERMO-IT-ISOLATION: isolation width of Thermo ion-trap MS2

**Goal.** Ion-trap MS2/MS3 of Thermo files carry no isolation width in the mzML; msconvert writes one. Settle the width field of the reaction on a second ion-trap run with an msconvert reference (public file; the download runs on the owner's Mac or after it is in the private data repository), then write the offsets.

**Read first.** `docs/agenti/readers-thermo-precursors.md`, `vendor/opentfraw/src/reaction.rs`, the merged PR 4267.

**Done means.** offsets equal to msconvert on two ion-trap runs; synthetic fixture in the repo; parity. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
