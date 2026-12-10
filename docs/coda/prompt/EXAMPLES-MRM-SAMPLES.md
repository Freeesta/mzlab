Read docs/coda/BRIEF.md.

# EXAMPLES-MRM-SAMPLES: add the five MRM samples so the calibration can be used

**Goal.** The MRM example today holds four standards only: a user can draw a calibration line but has no sample to read on it. The lab series has MRM runs of the same irradiation at the five times of the Full Scan examples (0, 5, 10, 15, 30 min), same method, same transitions (Quant and Qual of the parent). Added to the example, the user builds the line and sees the parent fall in the samples, the same fall as in the Full Scan chip: the story closes. Checked on the data: the five samples fall inside or just below the range of the four standards, the t0 sample inside it, the others near the lowest standard, so the decay reads on the line.

**Needs owner decision (first).** The files are real lab data from the private data repo, the same kind as the four standards already public (small, about 0.5 MB each, from the `B_MRM-t*` series). Publishing them is the owner's choice. The PR is opened only after the answer; the card lists per file what becomes public: the chromatograms of two transitions (peak shape, RT, intensities), the sample times in the name, nothing else.

**Read first.** `mzlab/web/shell.js` (`DEMO_SETS`), `docs/agenti/transitions.md`, `docs/agenti/role-words.md`, `docs/agenti/reference-library.md`.

**Do.**
- Copy the five files to `mzlab/web/esempi/` as `MRM-Sample-0min.mzML` .. `MRM-Sample-30min.mzML` (names that mzLab reads as time, as the Full Scan names are). Never edit their bytes (they are the MSConvert output of the lab); check with `tools/library.py` or the manifest that the source is the same run family. Keep indexed mzML as written.
- `DEMO_SETS.mrm` in `mzlab/web/shell.js`: standards first, then samples; check that the role words (standard / sample) are read from the names and that the calibration tool picks the concentrations from `ppm` and the times from `min`; if not, fix the reader (Rust), not the names.
- Size budget: the site fetches only the chosen group; the group grows by about 2.5 MB. Check `python3 tools/controlla.py` and the example-size guard.
- A test that opens the MRM group and calibrates: samples found, line fitted, parent area falls with time (relation only, no values in the test; compare to a synthetic expectation).

**Done means.** MRM chip loads 9 files; calibration of the parent reads the five samples; `pre_pr.py` green; the e2e of the demo opening passes by name; the PR body lists the new files and the decision.

**Out of scope.** Other MRM samples of the series (45, 60 min).

**Follow-ups.** Closing step of the brief.
