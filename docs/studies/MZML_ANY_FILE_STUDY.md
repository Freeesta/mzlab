# Any mzML: a sweep of public files against an independent reader (December 2026)

Goal set by the owner: mzLab opens every mzML, whatever wrote it and however odd or damaged, with the same result in the site, the app and the CLI. Standard: HUPO-PSI mzML 1.1 (https://www.psidev.info/mzml), its schema and the PSI-MS vocabulary.

## Method
- Corpus: 524 public mzML files from the test data of HUPO-PSI/mzML (the official examples, drafts 0.93 to 1.1), OpenMS, pymzML, pyteomics, MZmine, ms_deisotope and psims, fetched from GitHub. Writers: ProteoWizard/MSConvert of many years, OpenMS, MZmine, Waters and Agilent exports, hand-edited and deliberately broken files. None is stored in this repository.
- Each file: `mzlab-cli file info`, `file channels`, `estimate`, `file validate` (exit code, error key, MS1/MSn/chromatogram counts) against pyteomics (lxml, psims, pynumpress) as the independent reader.
- The sweep script lived in the session's temporary folder; queue row `MZML-CORPUS-SWEEP` makes it a tool.

## Result before the fixes
502 of 524 opened. 33 files were refused or gave counts different from the reference; 8 of them rightly (four empty files, a gzip broken at the head, a validator configuration that is not an mzML, two spectra with no level, read as MS1).

| Case | Files | Cause | Now |
|---|---|---|---|
| Numpress Pic intensities typed "32-bit integer" (MSConvert, MZmine) | 3 MZmine (Orbitrap GC, MSn, timsTOF PASEF) | the rewrite to plain floats kept the integer term: the engine read twice the values (`err.file.mzmlLengths`) | read (`np_rewrite` `SHAPE`) |
| Numpress mzML in `file info`/`channels`/`method` | same | the CLI opened every `.mzML` with the core reader, which reads plain arrays only | read through the registry (`extract::open_sample`) |
| index list that skips a spectrum (file cut by hand, index kept) | pymzML `example.mzML` | table from the list, engine from the stream: `err.file.index` "more spectra than scans" | list set aside, file walked (`scantable/listed_check.rs`) |
| drafts 0.99 (`msLevel` attribute, `spectrumDescription`, `paramGroupRef`, `ionSelection`) | 5 HUPO examples | every spectrum read as MS1, no precursor | read like 1.1 (`spechead/legacy.rs`) |
| NaN m/z points (Waters export) | HUPO `2min.mzML` (37 of 38 spectra) | whole file refused (`err.file.nonFinite`) | row `MZML-DAMAGED-SPECTRA` |
| broken arrays in one spectrum (base64, different lengths, Numpress) | HUPO `tiny2_SRM` 0.99, OpenMS `FileFilter_39_input_corrupt` | whole file refused | row `MZML-DAMAGED-SPECTRA` |
| drafts 0.93 named `.xml` | 3 HUPO examples | not accepted by name | row `MZML-DRAFT-XML` |
| zstd compression (`MS:1003780`..`1003782`, OpenMS 3.5) | OpenMS `MzMLFile_zstd` | read as plain bytes: `err.file.mzmlLengths` | row `MZML-ZSTD` |
| wrapped: `.mzML.bz2`, `.mzML.zip`, `.mzML.gz.gz` | 6 OpenMS | not accepted | row `MZML-WRAPPED` |
| broken XML outside the spectra (missing `<indexedmzML>` start, extra content) | OpenMS `IndexedmzMLFile_2/3_broken` | `err.file.xml` | row `MZML-XML-RESYNC` (tolerant readers study) |

Right as they are: empty files (`err.file.notMzml`), a gzip broken at the head (`err.file.zlib`), files with only chromatograms or only MSn where `estimate` has no MS1 to measure (`err.run.data`).

## After the fixes
33 down to 24: on the 53 non-OpenMS files from 16 to 7 (NaN points, a broken SRM draft twice, the three 0.93 names, the configuration file); the 17 OpenMS files are all in the rows above or right as they are.

## Standard features still to check
Not covered by counts: ion mobility per scan and as an array (`MS:1002476`, `MS:1002815`, `MS:1002893`), FAIMS compensation voltage (`MS:1001581`), scan combinations, `product` windows, `scanSettings`, `sampleList`, several source files, spectra with only an m/z array. Row `MZML-STANDARD-AUDIT` walks the specification section by section.
