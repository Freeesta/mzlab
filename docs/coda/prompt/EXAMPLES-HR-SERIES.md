Read docs/coda/BRIEF.md.

# EXAMPLES-HR-SERIES: a cleaner HRMS series for the example

**Goal.** The HRMS example today is four timolol points (0, 5, 10, 30 min) cropped to an RT window, and the owner finds that in the earlier crops many signals made no sense (the crop did not isolate the compound). **Owner decision (10 Dec 2026):** keep only TWO files, the 0 and 10 min points, in the already centroided version (the ones deposited with the public series, lighter), cropped so that the compound is clearly visible: its peak, its isotopes and its DDA MS2, without the unrelated signals.

**Needs checking first.** Which exact files are the centroided deposited ones (library or data repo, Zenodo CC-BY-4.0 record of the series; keep the citation in the README). The 0 min file has the parent only; the 10 min file also shows the products (loss of two hydrogens, addition of oxygen): check with the engine that both show up in the crop.

**Read first.** `mzlab/web/shell.js` (`DEMO_SETS`), `mzlab/web/esempi/README.txt` (or `LEGGIMI.txt` if EXAMPLES-STORY-TEXT is not merged), `docs/agenti/INDICE.md` (grep `feature table`, `trend`), `docs/agenti/reference-library.md`.

**Do.**
- Crop each file to the RT window and m/z range that hold the parent, its products and the MS2 scans of the parent; drop the rest (find the crop recipe in `docs/agenti/` or `tools/`; if none, write `tools/crop_example.py` over the Rust reader, deterministic, tested on a synthetic file). Keep centroids, MS2, indexed mzML.
- Replace the four HRMS files in `mzlab/web/esempi/` by `HRMS-0min.mzML` and `HRMS-10min.mzML`; update `DEMO_SETS.hrms`, the README and every test or fixture naming the old ones (list them in the PR body; re-pin byte-exact ones and say so).
- Check the 3D map and the XIC of the parent read well with default settings.

**Done means.** HRMS chip shows two files with only meaningful signals; `pre_pr.py` green; e2e of the HR demo passes by name; each file lighter than the current ones.

**Out of scope.** Other compounds; the Full Scan group.

**Follow-ups.** Closing step of the brief.
