Read docs/coda/BRIEF.md.

# CONTROLLA-BASE-NARROW: shrink the size base of `controlla.py`

**Goal.** 26 entries of the size base of `tools/controlla.py` are now under the limit; the base can only shrink. Run `python3 tools/controlla.py --update` and commit the narrower base. Proposed by PR 4384.

**Read first.** `tools/controlla.py` (docstring: how the base works).

**Done means.** the base has no entry under its limit; the check is green. `python3 tools/pre_pr.py` green.

**Out of scope.** Raising any limit.

**Follow-ups.** Closing step of the brief.
