# mzML 1.1.1 standard audit (14 Dec 2026)

Scope: what mzLab does with each part of mzML 1.1.1 on read (`mzml.rs`, `spechead.rs`, `scantable/`) and on write (`mzmlwrite/`). Method: reading the code and the matrix in `docs/agenti/mzml-matrix.md`; the two rows marked "probe" were run on a synthetic file. Other rows say "code reading" and need a fixture before a fix. No real data and no measured values are used. Out of scope: mzMLb, mzData, zstd, IM/DIA (own rows).

## Elements

| Element | Read | Written mzML |
|---|---|---|
| `cvList`, `fileChecksum`, `indexList`, `indexListOffset` | not needed to read; offsets used when sound | written, indexed |
| `fileDescription` / `fileContent` / `sourceFileList` | not read | written (`source_terms.rs`) |
| `contact` | not read | not written |
| `referenceableParamGroupList` and refs | read, terms resolved | not used |
| `sampleList` | not read | written |
| `softwareList`, `dataProcessingList` | not read | written |
| `scanSettingsList` (`targetList`) | not read | not written |
| `instrumentConfigurationList` | analyzer names read | written |
| `run`, `spectrumList`, `chromatogramList` | read (counts used) | written |
| `spectrum`: level, polarity, profile/centroid, filter string | read | written |
| `scanList` / `scan` / `scanWindowList` | first scan time; window read | written |
| `precursor`, `isolationWindow`, `selectedIon`, `activation` | read (immediate precursor used) | written |
| `product` / `isolationWindow` | read for SRM windows | not written (`productList` absent) |
| `binaryDataArray`: m/z, intensity, time, mobility | read (f32/f64, zlib, Numpress via the `aperti` reader) | written |
| `binaryDataArray`: any other array | skipped | not carried |
| `chromatogram` TIC, BPC, SRM, pressure, absorption | read | written |
| prolog `encoding` other than UTF-8 | refused (probe: UTF-16 and ISO-8859-1 give `err.file.xml`) | UTF-8 only |

## Gaps that change results

1. **MZML-ENCODINGS** (#4957) (probe). A UTF-16 file (with BOM) or one that declares `ISO-8859-1` is refused as bad XML. Some Windows exporters write UTF-16. Fix: detect BOM and prolog `encoding`, transcode to UTF-8 in the stream before the XML reader, in the engine only (site, app and CLI share it).
2. **MZML-FAIMS-SPLIT** (#4958) (code reading). The compensation voltage `MS:1001581` of a scan is not read from mzML. A FAIMS file with several voltages mixes them in one chromatogram. The raw reader already writes the term; the reader of the written mzML should split like polarity.
3. **MZML-SCAN-SUM** (#4959) (code reading, test shows "first scan time"). A `scanList` with several `scan` elements (combination `MS:1000571` sum, or the other combination terms) takes the first scan time and ignores the combination term, so the spectrum is not marked as a sum and its time range is lost. Fix: keep the start and end time of the combination, say it in the scan row.
4. **MZML-TITLE** (#4960) (code reading). The spectrum title `MS:1000796` is not in the scan table; it is shown only as a parameter pair in the scan info panel (`scaninfo.rs` lists every cvParam by name). It is not a label in the scan list and its write-back is unchecked. Do not put it in the `filter` column: scans are grouped and written by that string, and titles are unique per scan. A real fix needs a new interned column (positional JSON, memory per scan, e2e goldens): an owner decision.
5. **MZML-EXTRA-ARRAYS** (#4961) (code reading). Charge (`MS:1000516`), signal-to-noise (`MS:1000517`) and the non-standard named arrays other than the DAD matrix are skipped and then lost when the file is converted. Fix: keep them as extra columns of the scan row, write them back.
6. **MZML-PRODUCT-WRITE** (#4962) (code reading). `productList` is not written, so an SRM transition of a spectrum is lost on round trip.
7. **MZML-SCANSETTINGS** (#4963) (code reading, low priority). `scanSettingsList` and `contact` are neither read nor written; round trip loses them.

Rows 1 to 4 are small and change what the user sees; 5 to 7 need a design decision on where the columns live.

## Fixtures

Each gap gets its fixture in `tools/mzml_variants.py` in the PR that fixes it (invented numbers only). This study adds none.
