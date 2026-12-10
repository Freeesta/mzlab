Read docs/coda/BRIEF.md.

# RAW-OPEN-BENCH-VENDOR: the table that proves the claim

**Goal.** Study and measures: `docs/studies/THERMO_OPEN_STUDY.md` (owner, 9 December 2026: opening a Thermo `.raw` must be faster than in the vendor's programs). «Faster than the vendor's programs» needs numbers taken on the same PC with the same file. FreeStyle and Xcalibur run on Windows only, so this is not the owner's Mac. Build the mzLab half as a tool and write the protocol of the vendor half for the owner to run by hand; no vendor binary is inspected, automated or redistributed.

**Read first.** `docs/studies/THERMO_OPEN_STUDY.md`, `docs/agenti/thermo-speed.md`, `crates/mzlab-desktop/examples/` (the benches there), `docs/agenti/test.md`.

**Build.**
- `tools/bench/open_times.py` (and what it needs in Rust behind the existing CLI or an example): for one file it prints, cold and warm, the time to the first TIC, to the first spectrum, to the first XIC of a given m/z and to a second XIC, for the app engine; JSON with stable keys and a Markdown table.
- `docs/agenti/open-bench-vendor.md`: the hand protocol. Same PC, same file on the internal disk and on a USB disk; cold = after a restart; for each program open the file and time with a screen recording at 60 frames per second (count frames from the click to the first drawn TIC, from a click on the TIC to the spectrum, from Enter on a mass range to the drawn trace, then a second mass range); three repeats; the versions of Windows and of each program written down. The file is a public `.raw` (name its accession), never a file of the lab.
- A results table in `docs/studies/THERMO_OPEN_STUDY.md`, empty cells for the vendor columns until the owner fills them.

**Done means.** The tool runs in the cloud on a synthetic file and its JSON keys are pinned in a test; the protocol can be followed by someone who has never seen the repo (try it on the text: every step names what to click and what to write down); nothing in the repo quotes a number for a vendor program that the owner did not measure. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
