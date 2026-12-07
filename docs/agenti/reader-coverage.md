# Reader coverage: which vendor files were tried and with what proof

`tools/reader_coverage.py` (tests in `tests/test_reader_coverage.py`) answers one question with facts: for each format, instrument and kind of acquisition, was a real file opened, and was the result compared with anything independent? The public table is `docs/reader-coverage.md` (generated, never edited by hand); the README points to it and claims nothing more than it shows.

## How to run
- `python3 tools/reader_coverage.py sweep --second` (needs the data repository, else «SKIPPED: no data»): for every vendor input of `dati/formati` (a `.d`/`.raw` folder is one input; `.zip` archives are extracted in the work folder) it runs `mzlab-cli file info --json` and `file convert --report`, and keeps one JSON line per input in `WORK/sweep.jsonl` (resumable: a line already there is not redone; delete the lines of a family to redo it after a reader change).
- `--second` builds a helper crate in the work folder (never in the workspace: `openmassspec-io` with every reader, Apache-2.0, no vendor library) and converts each input with it too; the two mzML are compared spectrum by spectrum (count, level, RT, points, m/z within 1 ppm or 0.001 Da, summed intensity).
- `python3 tools/external_reference.py --json WORK/reference.json` adds the comparison with the mzML of an independent converter (msconvert or the depositor) for the datasets of `tools/external_reference.json`.
- `python3 tools/reader_coverage.py table --write` joins the three into `docs/reader-coverage.md`: accession, instrument name as the file states it, outcome, proof. No value read from the data, and the owner's own files (`privati/`) never appear.
- The cloud containers cannot reach Zenodo, PRIDE, MetaboLights or Metabolomics Workbench (egress policy): new public files are added to the data repository from the owner's computer, then the sweep is run again.

## Outcomes and proofs
- Outcome: `reads`, `partial` (loss stated, exit 3), `refused` (keys of `UNSUPPORTED`: a format or instrument the program says it does not read), `input not whole` (keys of `NOT_WHOLE`: the deposit is cut, unfinished or lacks its data), `fails` (any other error), `crash` (panic or timeout: never seen).
- Proof, strongest first: `reference: equal | differs in <checks>`, `second reader agrees | differs: <first difference>`, `none`. A run of chromatograms only (MRM) cannot be compared with the second reader, which writes spectra: its proof is `none` unless a reference exists.
- «second reader differs» is a question, not a verdict. Triage of 2026-12-07: Shimadzu `.qgd`/`.lcd`, its m/z are twice ours and ours match the method range and the alkane fragments (its defect); Agilent Q-TOF, it writes the scans with no peaks and we omit them without a count (ours, open); Thermo FT, it writes the profile where we write the vendor centroids (a stated choice, RE-4); Bruker TDF, same summed intensities, points merged differently, m/z within a few ppm (its fallback calibration); SCIEX, it declares its own m/z unreliable.

## State on 2026-12-07 (225 public inputs)
- 192 read with no error, 2 in part, 20 refused, 9 inputs not whole, 1 fails, 0 crashes.
- Of the 192 that read, 16 have a reference (2 equal, 14 with differences, most of them known and listed in the manifest), 13 agree with the second reader, 18 differ from it, and **145 have no independent proof**: they open, nothing more is known.
- Found by the first sweep and fixed in the same PR: Bruker TSF block length (the first `u32` is the whole block, `bruker.md`): the MS1 MALDI frames were read as cut, 0 spectra; Shimadzu scans stored out of m/z order made the converter refuse its own mzML (`shimadzu/reader.rs` `ascending`); `tools/external_reference.py` read the old report keys and had stopped working unnoticed (now `report_items`, and a test ties its keys to `file convert --help`); its `sample` used an `INPUT@ID` form the CLI no longer takes (now `--sample`); nine expectations of the manifest that pass today were removed.
- Open, each a task of its own:
  1. (closed) SCIEX `.wiff` MRM read in part on three public runs whose files are whole (API 4000, Triple Quad 5500, QTRAP 5500 scheduled MRM): newer acquisition software writes the highest value of an MRM or SIM cycle in the index field read as a point count, so whole cycles were counted as damaged; the values were always read whole (`wiff/losses.rs` `cycles`).
  2. Three unexpected differences from msconvert on ProteoWizard's Thermo test files: precursor count on an LTQ Velos run, selected ion on an MSX run, a three-scan run whose mzML fails our own validator with `required.term`.
  3. Agilent scans without peaks are omitted and not counted.
  4. Agilent triple quads: every model is reported with the same instrument name, and the SRM chromatograms carry no polarity.
  5. `file info` calls LC-SRM runs of a TSQ `infusion` and an API 4000 run `empty`.
  6. Waters SONAR: 3 spectra where msconvert writes 600 (WA-07).
  7. The Convert help text of the site still says Waters, Shimadzu and Bruker are not read directly.
- Missing from the corpus (no public file found yet): SCIEX 3200 QTRAP, enhanced resolution, MS3, multiple periods; Waters small DDA; Shimadzu with a reference mzML. The owner's own 3200 QTRAP files (Q1 scan, MRM, product ion) are swept and compared with their msconvert mzML privately, never in the table; no enhanced or IDA run of that instrument can be tried yet.
