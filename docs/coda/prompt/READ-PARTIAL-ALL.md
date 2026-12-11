Read docs/coda/BRIEF.md.

# READ-PARTIAL-ALL: a damaged or cut file is flagged and still opened with what can be read

**Goal.** Owner's rule (11 Dec 2026): when a file is damaged, cut short or unfinished, mzLab says so clearly and still opens it with everything it can read, instead of stopping at the error. Today this holds for one case only: a cut Astral `.raw` opens with its intact MS1 scans and `meta.truncated` warnings (exit 3). Three other public Thermo files are refused outright (GNPS-RAW-CHECK, `docs/studies/COMPETITORS_2026_12.md`): two Q Exactive deposits cut early (`err.file.rawTruncated`, 3.6 MB and 15 MB of 102 and 72 needed) and an Orbitrap Ascend run whose header declares zero scans (`err.file.rawUnfinished`). Make all readers follow the rule, in site, app and CLI with the same bytes.

**Read first.** `docs/agenti/reader-coverage.md`, `vendor/opentfraw/MODIFICHE-MZLAB.md` (`robust.rs`: `whole_prefix`, `ordered_prefix`), `crates/mzlab-core/src/raw.rs` (error mapping), `docs/agenti/reference-library.md`.

**Files.** The three Thermo files are in the private library (ids 552f5a3b84f5993e, e9fc194c4fc63aa4, 89c7d6035dbfaa98; `python3 tools/library.py fetch ID`), with the cut Astral (8904eeda31d5b2a7) as the case that already works. No values from them in the repo.

**Do.**
1. Thermo: when the scan index is missing (cut before it, or run not closed), recover scans by walking the data packets after the run header, as far as they are whole; keep the scans whose packet and event can be read, drop the rest, and say how many were kept and why. If truly nothing can be read (no run header), keep today's error. Check what msconvert and upstream `opentfraw` 4.0.0 do; neither may recover, which is fine, our rule is the owner's.
2. Every other reader (SCIEX `.wiff`/`.wiff.scan`, Agilent `.d`, Bruker TDF/TSF, Waters, Shimadzu, mzML/mzXML, ANDI netCDF, zip): build a cut copy of a synthetic file of each (`tools/dati_sintetici.py`, and truncation at a few offsets) and record today's behaviour in a table in the PR: opens partly / clear error / crash. Fix the ones that refuse while readable data exist; a large reader-specific fix gets its own row.
3. One way to flag it everywhere: a warning shown in the site and app on open (lang key, short label with the detail in the tooltip, owner UI rule), in `file info --json` and the convert output as a stable key (for example `partial: {kept, total_declared, reason}`), and a distinct exit code already used for partial reads (3). A written mzML from a partial file carries a userParam that says so.
4. Tests: per reader, a truncated synthetic file opens with the kept count and the warning; parity site/app/CLI.
5. Fix the nonsense offset in the truncation warning (an offset read from the missing part of the file, e.g. "starts at byte 4648476117298214657"): clamp or omit offsets beyond the file length.

**Done means.** The two cut Q Exactive files and the Ascend file open with whatever is readable (or give a precise reason if no scan is readable), the table of all readers is in the PR, warning visible in site, app and CLI, `python3 tools/pre_pr.py` green.

**Out of scope.** Repairing files on disk; guessing scans that are not in the file.

**Follow-ups.** Closing step of the brief.
