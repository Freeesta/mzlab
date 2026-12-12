Read docs/coda/BRIEF.md.

# RAW-VERSION-NEAREST: a Thermo .raw of an unknown format version opens with the nearest known layout, checked, and says so

**Goal.** Owner's request (11 Dec 2026): when a new Orbitrap or a new Xcalibur writes a `.raw` with a format version mzLab has not seen, mzLab must still show what it can read instead of refusing the file. Today `vendor/opentfraw/src/header.rs` refuses any version outside `robust::VERIFIED_VERSIONS` (57, 63, 64, 66) with `err.file.rawVersion`; the tolerance study (`docs/studies/TOLERANT_READERS_STUDY.md`, cases T1 and T2) changed only the version number of a sound library file (64 to 65, and to 67) and the whole file was refused, although every byte of it is in the known layout. The documented layouts of 8, 47, 60 and 62 are refused too.

**Read first.** `vendor/opentfraw/src/robust.rs` (the reason for the whitelist: "a layout read on trust would give values nobody checked"), `vendor/opentfraw/MODIFICHE-MZLAB.md`, `vendor/opentfraw/src/scan_event.rs` (`size_for_version`), `run_header.rs`, `crates/mzlab-core/src/raw.rs` (`thermo_error`), `docs/agenti/reader-coverage.md`. Public sources only (upstream opentfraw 4.0.0, unfinnigan notes, ThermoRawFileParser output); never decompile.

**Do.**
1. An unknown version is read with the nearest known layout: the highest verified version below it, or 66 for anything above 66; the documented 8, 47, 60, 62 with their own layouts. Record the choice (`version: {found, read_as, verified: false}`) in `method/1`, `file info --json`, the conversion report and a userParam of the written mzML.
2. Plausibility checks decide whether the guess holds, on the whole index and on a sample of scans (first, last, and about 50 spread over the run): RT ascending and inside the run header's range, scan numbers inside first..last, event count and packet sizes consistent with the next offset, m/z inside the event's mass range, finite values, MS level 1 to 10. All pass: the file opens with the warning `warn.raw.versionGuessed` (version found, layout used, checks passed). One structure fails: drop that structure as a `Warning::Skipped` the way the logs are skipped today. The scan index or the run header fails: refuse with `err.file.rawVersion` naming the check that failed, the version and the layout tried.
3. The same rule for an unknown scan-event preamble size or trailer layout inside a known version: read what the checks accept, skip the rest with a note.
4. Tests: synthetic `.raw` (or a header patched in a temp copy of a test fixture) with versions 65 and 67: opens, warning, same scans as with 64/66; a version whose layout really differs (junk index) is refused with the failed check named. Site (thermo module), app and CLI give the same bytes.

**Done means.** A library `.raw` with its version number changed to 65 or 67 (temp copy, never committed) converts with the same spectra as the original, the guessed-version warning on stderr and in the JSON (exit 0; exit 3 only when a structure was dropped). `python3 tools/pre_pr.py` green. Module sizes in the PR body.

**Out of scope.** Decoding new structures of a real new instrument (that needs its file, donated: see READ-REPORT-ONE).

**Follow-ups.** Closing step of the brief.
