Read docs/coda/BRIEF.md.

# DRAW-HIDDEN-LAYOUT: start Ketcher from a hidden Draw page with a real size

**Goal.** Ketcher starts from a hidden Draw page laid out with a real size (page off screen instead of `display:none`, or a refit and resize once shown); then the `loading` fix and its test come back.

**Read first.** `mzlab/web/` Draw page start code, PR 4446, queue row DRAW-HIDDEN-START (stays).

**Done means.** Bars and zoom are right right after opening Draw; the `loading` fix and its test are back; `python3 tools/pre_pr.py` green.

**Out of scope.** Other Draw changes.

**Follow-ups.** Closing step of the brief.
