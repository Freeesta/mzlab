Read docs/coda/BRIEF.md.

# RAW-PRM-DIA-SWEEP: confirm the kind of PRM and DIA Thermo files

**Goal.** After PR 4544, run `python3 tools/reader_coverage.py sweep` and the Orbitrap fixtures to confirm the kinds in `acq_why` on the study files, and adjust the thresholds in `acquisition.rs` only with evidence.

**Read first.** The area file under `docs/agenti/` of the code it touches and the files named in the goal.

**Done means.** A table of file (anonymous label), kind before and after in the PR body; no real names or values in public text. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
