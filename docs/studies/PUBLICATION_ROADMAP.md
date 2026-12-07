# Publication roadmap (December 2026)

Path to the first mzLab paper and the work Claude can take from the queue. Dates are indicative; each stage is done when its criteria hold, not on its date. Scope set by the owner: the preprint and the first paper cover SCIEX `.wiff`/`.wiff.scan` (QTRAP) and Thermo `.raw`; the title does not claim vendor neutrality.

## Early preprint (ChemRxiv, 15 January 2027)
The preprint shows a reduced but complete proof; the wide validation of the stages below goes into the journal paper and a second preprint version. Needed: v1.0.0 with its DOI; SCIEX MRM files that are read only in part fixed; the three Thermo differences against the reference (THERMO-REF-DIFFS) fixed or explained; the owner's `.wiff` files (MRM, full scan, MS2, EPI, EMS) plus at least 10 public `.wiff` from 2 more QTRAP models and at least 10 public `.raw` from 2 Orbitrap families equal to msconvert (run in Docker on the owner's Mac); one calibration series with median MRM area difference under 5% against Analyst; four figures; about 3,000 words approved by the supervisor.

## Stages

| # | Stage | When | Done when | Queue rows |
|---|---|---|---|---|
| 1 | Citable release | Dec 2026 | v1.0.0 published, Zenodo DOI resolves, `CITATION.cff` carries it, Software Heritage copy exists | CITATION-RESEARCH, RELEASE-1-0-PREP |
| 2 | `.wiff` and `.raw` readers validated | Dec 2026 - Jan 2027 | at least 30 public `.wiff` files from at least 3 QTRAP models; per file the same spectra, chromatograms, m/z, intensities and MRM transitions as msconvert (zero difference or a stated tolerance); one command rebuilds the table | WIFF-PUBLIC-SET, WIFF-PWIZ-REPORT |
| 3 | Quantitation validated | Jan - Feb 2027 | median peak-area difference under 5% against Skyline (Panorama Public documents) and the instrument software; Bland-Altman plot; back-calculated standards within 15% (20% at the LLOQ, ICH M10); every large difference explained | QUANT-COMPARE |
| 4 | External users | Jan - Mar 2027 | at least 3 people from at least 2 labs finish the trial on their own data; every report fixed or answered | EXT-USER-KIT |
| 5 | Case study and figures | Feb - Mar 2027 | one command rebuilds every figure and supplementary table from CLI output; the data behind the paper have a DOI or a written reason to stay private | PAPER-FIGURES |
| 6 | Second preprint version and submission | Apr - May 2027 | updated ChemRxiv version; paper submitted (candidates: J. Cheminform., JASMS, Anal. Bioanal. Chem.) | - |

Paper B (mzFlow and AI agents, Mar - Dec 2027): a protocol written before measuring, tasks with known answers, at least three models from two vendors, five repeats per task, compared with manual analysis and mzmine; every run published as an `mzrun/2` record. Queue row: AGENT-BENCH-TASKS (from March 2027).

## Owner and supervisor steps
Connect Zenodo and publish the release; add the ORCID; approve downloading public datasets on the owner's computer (data sites are not reachable from cloud sessions); export peak areas and curves of one calibration series from the instrument software; choose authors, external labs, the case study, which real data to deposit, the journal; ask the university technology transfer office about reading `.wiff` without the vendor library.

## Rules for the validation work
Comparison scripts are developer tools under `tools/valida/` (like `tools/validate_feat.py`), not product functions. Public datasets are referred to by accession and checksum. Results on the owner's files stay in the private repository.
