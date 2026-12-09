Read docs/coda/BRIEF.md.

# RAW-PRM-DIA-KIND: PRM and DIA Thermo runs get the right kind

**Goal.** PRM runs (Lumos, QE HF) are classified as infusion and a Lumos DIA run is labelled DDA. Classify from the scan events (targeted MS2 list over a gradient = PRM; fixed wide windows cycling = DIA) and log the reason. Found by the Orbitrap study of 8-9 December 2026 (23 public Thermo files compared with msconvert; owner's notes, files on the owner's Mac).

**Read first.** `docs/agenti/raw-ms2.md`, the `file info` kinds area file named by `docs/agenti/INDICE.md` (grep `kind`).

**Done means.** synthetic PRM and DIA files get their kind with the reason; other kinds unchanged; parity. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
