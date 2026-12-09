Read docs/coda/BRIEF.md.

# THERMO-PRM-DIA-KIND: A PRM run is not an infusion and a DIA run is not DDA

**Goal.** `file info` and `file method` name the acquisition of a Thermo `.raw` correctly for targeted MS2 (PRM, tSIM) and for DIA on tribrid instruments.

**Why.** The Orbitrap study found a Lumos PRM file and a Q Exactive HF PRM file classified as infusion (every scan is MS2, there is no survey scan), and a Lumos DIA file labelled DDA. The kind decides which views and defaults the site offers.

**Read first.** `docs/agenti/INDICE.md` (file info, method), the code that decides the kind (`grep -n "infusion" docs/agenti/mappa.md`), `vendor/opentfraw/src/scan_event.rs` (`is_dependent`, `is_dia`: a tribrid DIA event is not flagged dependent and carries its window as a reaction). Fixtures are public files that are not in any repository (name, source and sha256 in `~/mzlab-riferimenti/orbitrap-studio/da-portare/FIXTURES.tsv` on the owner's Mac, each with `NAME.pwiz-headers.mzML.gz`, the msconvert mzML without binary data); project memory `studio-orbitrap.md` says how to bring them into a chat. The Lumos PRM fixture is `TRUB1KO_R2.raw`.

**Done means.** 1. The rule for each kind is written down with the evidence it uses (dependent flag, repeating precursor list, isolation widths, presence of survey scans, a scheduled inclusion list). 2. PRM, tSIM, DIA, DDA and infusion each have a unit test with invented scan tables. 3. The fixture files get the right kind; the files of the data repository keep theirs (`python3 tools/reader_coverage.py sweep`). 4. Same answer in site, app and CLI.

**Out of scope.** New views for PRM.

**Follow-ups.** Closing step of the brief.
