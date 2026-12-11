Read docs/coda/BRIEF.md.

# ASTRAL-MZ-ORDER: Astral MS2 scans with m/z out of order make the mzML invalid

**Goal.** A public Orbitrap Astral DDA TMT run with FAIMS (MassIVE MSV000096674, file `az06352_yh_4cell_plexA_f03.raw`, 880 MB, format version 66) fails the conversion with `err.file.mzmlInvalid`: the validator finds an m/z array that is not ascending on an MS2 Astral analyzer scan (ASTMS; first one at spectrum index 10446). `file info` works (82,673 scans) and msconvert writes all 82,673 spectra without trouble. Find why the m/z come out unordered, fix the reader, and get the same spectra as msconvert. Found by GNPS-RAW-CHECK (11 Dec 2026, `docs/studies/COMPETITORS_2026_12.md`).

**Read first.** `docs/agenti/reference-library.md`, `docs/agenti/reader-coverage.md`, `vendor/opentfraw/MODIFICHE-MZLAB.md`.

**Reproduce.** `python3 tools/library.py fetch az06352_yh_4cell_plexA_f03.raw --with-conversions` if the owner uploaded it to the library; otherwise ask the coordinator for a session on the owner's Mac, where the file is in `Progetti/mzLab/gnps-raw/` and the msconvert output in `Progetti/mzLab/gnps-work/`.

**Do.**
1. Before writing code, read what upstream `opentfraw` 4.0.0 (Sigilweaver/OpenMassSpec, Apache-2.0) changed for version 66 and Astral spectra (packet types, ASTMS centroid blocks, multiple segments). Port the fix if it exists, with attribution in `MODIFICHE-MZLAB.md`.
2. Likely causes to test: two segments or two mass ranges concatenated instead of merged, a packet type read with the wrong stride, FAIMS CV scans with their own layout. The fix belongs in the reader, not in a sort after reading, unless msconvert itself sorts (then sort and log it).
3. Compare all 82,673 spectra with the msconvert mzML (count, level, RT, points, m/z, intensity) with `tools/reader_coverage.py references` or `tools/reference_tree.py`.
4. A synthetic test that builds the failing packet layout (invented values) and checks ascending m/z, same bytes in site, app and CLI.
5. Same PR, small: the truncation warning on a cut Astral file printed a nonsense offset ("scan N starts at byte 4648476117298214657"), read from the missing part of the file. Clamp or drop offsets beyond the file length in the warning text.

**Done means.** The file converts, every spectrum matches msconvert (except the declared centroid/profile label), synthetic test added, `python3 tools/pre_pr.py` green. No m/z, RT or intensity values from the file in the repo.

**Out of scope.** Other Thermo families; speed.

**Follow-ups.** Closing step of the brief.
