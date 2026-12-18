# SCIEX TOF `.wiff`: what was tried and what the format says (issue #5797)

Check of 18 Dec 2026 on the public TripleTOF, X500 and ZenoTOF files of the data repository and of the reference library (`tools/library.py`). Every file was opened with `mzlab-cli file info` and `file convert --report`. Method of the coverage table: `reader-coverage.md`. Format facts of the `.wiff` and its TDC blocks: `wiff-full-spec.md` §4.

## Result today: every TOF file is refused, none is read wrongly
| Instrument | Files tried | Refusal | Why |
|---|---|---|---|
| TripleTOF 5600 (SWATH, IDA) | 2 | `err.file.wiffScanType` TOF MS | TOF scan types (8, 9) are not read yet |
| TripleTOF 6600 (SWATH) | 1 | `err.file.wiffScanType` TOF MS | same |
| ZenoTOF 7600 with its `.wiff.scan` (TOF-MS, SWATH; DDA and MRM-HR of the library) | 4 | `err.file.wiffNeeds2` | see finding 1 |
| X500 QTOF, ZenoTOF DDA and EAD, QStar Pulsar (deposit has no `.wiff.scan`) | 4 | `err.file.wiffNoScan` | for X500 and ZenoTOF the spectra are in the `.wiff2`, an encrypted container (`LEGAL.md`): not read by design, no protection is circumvented; the user exports mzML with the instrument software |

No TOF file gave data, so none can be wrong. The refusal comes from one Rust reader; `tests/test_parziali_parita.py` compares the site engine and the app on a synthetic TOF-MS refusal. No parity run was made on a real TOF file, because there is nothing to compare.

## Findings
1. **Wrong message on ZenoTOF.** A sample with a `Wiff2SampleInfo` stream is refused as «keeps its spectra in the `.wiff2`» (`wiff/extended.rs`). Four ZenoTOF runs whose `.wiff.scan` is present and holds the blocks get this message; two of them (the library DDA run and the public TOF-MS run) have no `.wiff2` beside them at all. The text should say TOF MS, like the TripleTOF one. Not changed here: no synthetic fixture carries a `Wiff2SampleInfo`, so the change needs a new fixture first.
2. **The TDC decoder of the spec is nearly right.** On two runs with an msconvert mzML (TripleTOF 5600 SWATH; ZenoTOF 7600 DDA from the library) the bytecode of `wiff-full-spec.md` §4.5 gives the msconvert points exactly: same count of non-zero points, same detector counts, same sum, same number of non-empty scans (one per `Idx` row with a size). The index row of every scan gives the TIC and the base peak that the mzML states.
3. **The bin step is a method setting, not 4 ticks.** msconvert's m/z is exactly linear in the point number inside a block. With `dt` = `TDCInfo` +32 the time of point `k` is `dt * (first_bin + step * (k + 1))`, then `m/z = ((t - t0) * a)^2` with the per-scan `a`, `t0` of `TOFCalibrationData` (fit residual 1e-14). `step` is 4 ticks on a TripleTOF 5600 MS1, 8 on its MS2, 6 on a ZenoTOF DDA run and 80 on a ZenoTOF TOF-MS run.
4. **`step` is the u32 at +56 of `ExperimentHeaderEx`** of each experiment (4, 8, 6 and 80 on the four runs above; 4 on the TripleTOF 6600 and 5600 IDA runs, which have no msconvert reference). The older code assumed 4 and no `+1` (`decode_tof_block`, fixed in the TDC step PR of #5883).
5. **msconvert profile arrays carry zero points.** Each non-zero point has zero-count neighbours in the mzML (50k points for 40k counts in one MS1). A reader that writes profile data must decide whether to reproduce them; the vendor-centroid conversion in the library is the other reference.

## Reference files
- Library (private `mzlab-dati` assets): ZenoTOF 7600 DDA and MRM-HR with `msconvert-default` and `vendor-centroid` conversions (`tools/library.py list --vendor SCIEX`).
- Data repository `dati/riferimenti_msconvert/formati/sciex/wiff/`: TripleTOF 5600 SWATH and ZenoTOF TOF-MS mzML. No reference for TripleTOF 6600, X500, the other ZenoTOF runs or any `.wiff2`.
- No public X500 run with a `.wiff.scan` was found; the X500 deposit has `.wiff` and `.wiff2` only.

## Follow-ups
Filed as an issue: read TOF MS and TOF MS/MS from the `.wiff.scan` (`WIFF-TOF-READ`, findings 1 to 5). The `.wiff2` is not a follow-up: its bytes look random (8.0 bits per byte) and `LEGAL.md` rules out reading encrypted formats. Rebuild only from the open format of the `.wiff`/`.wiff.scan` and from public files.
