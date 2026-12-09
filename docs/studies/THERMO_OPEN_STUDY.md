# Opening a Thermo `.raw` faster than the vendor's programs: study and plan

Asked by the owner on 9 December 2026: opening a `.raw` in mzLab must feel and be faster than in Xcalibur (Qual Browser) and FreeStyle. This file says what those programs do at opening (public sources only: manuals, release notes, the public file-format work behind `opentfraw`; no vendor binary was inspected), where mzLab's time goes today (measured), and the steps of the plan. Each step is a row of `docs/coda/CODA.md`.

## 1. What the vendor programs do

- **What appears first.** FreeStyle opens a raw data file with «the Chromatogram view at the top displays the TIC trace, and the Spectrum view at the bottom displays the first scan» (FreeStyle 1.8 User Guide, «Opening Raw Data Files or Sequence Files»). Qual Browser opens the same way, with a chromatogram cell and a spectrum cell.
- **Why that is cheap.** A `.raw` carries its own scan index: one fixed-size record per scan (72 to 88 bytes by file version) with the start time, the total ion current, the base peak m/z and intensity, the m/z range and the offset of the scan data (`vendor/opentfraw/src/scan_index.rs`). A TIC or a base peak chromatogram is that table and nothing else: a few megabytes for tens of thousands of scans, whatever the size of the file. One spectrum is one seek to its offset.
- **What is not cheap for them.** A mass chromatogram has no index in the file. The manual says the application «extracts these mass spectra from each stored scan and plots them against the analysis time» (same guide, «Analysis Modes»): every scan that passes the filter is read and summed at each request. The public reader library works the same way (`rawrr` calls it once per trace). So an XIC on a large file waits, every time, and a 2D map is a separate, slow view.
- **Where they run.** FreeStyle 1.8 SP2 asks for Windows 7 SP1 or Windows 10, 64-bit, a 3.6 GHz quad core and 8 GB of RAM (release notes). There is no macOS or Linux version: a side-by-side timing needs a Windows PC, not the owner's Mac.
- **Not documented.** Nothing public says how either program caches, reads ahead or uses threads. The plan does not depend on it.

Conclusion: they are fast at opening because they do no work at opening, and slow later. mzLab does the opposite: it reads every scan once and builds an m/z index, so every XIC and the map are instant afterwards, but nothing shows until that is done. mzLab can have both: show what the file's own index gives at once, answer the first questions straight from the file, and build its index behind.

## 2. Where mzLab's time goes (measured)

Cloud container, 4 vCPU, page cache warm, `raw_times` example (`release` profile), public file PXD077492 (31.8 MB Orbitrap DDA, 6916 scans):

| phase | time | note |
|---|---|---|
| open the reader with the file's scan index | 0.02 s | TIC, base peak, time, level and filter of every scan are known here |
| decode every scan | 0.024 s | what an XIC straight from the file costs, one thread |
| scan table | 0.27 s before PR 4515, 0.11 s after | header text written and parsed per scan (removed), trailer read per scan (still there) |
| table + `.mzidx` | 0.30 s before PR 4515, 0.13 s after | |
| SHA-256 of the file | 0.03 s | in parallel on the desktop |

The same phases on the owner's Mac with a 1.6 GB Orbitrap file on a USB SSD (measured by the chat of PR 4502): 4.5 s warm (index 3.1 s, `lr_entry` 1.3 s), 8 to 27 s cold with 5.7 s of CPU, while the disk reads the whole file in a row in 4.4 s. The site already draws a provisional TIC from the file's scan index while it copies the file (`native_early_tic`); the app gets the same with PR 4502 and the panel of PR 4516.

So in the app on `main` the time to the first TIC is the whole index; with those two PRs it is the first row of the table above. An index kept from an earlier run is already taken back without building (`crates/mzlab-desktop/src/kept.rs`, `kept_nat.rs`: size, date and a probe of both ends, no full hash): the plan is about the first opening of a file.

## 3. Plan

| step | row | what the user sees | expected |
|---|---|---|---|
| 1 | THERMO-TABLE-FAST (PR 4515) | index built in half the time | done: −56 % on an Orbitrap DDA file |
| 2 | PRs 4502 and 4516 (other chats), then RAW-OPEN-PREVIEW | the TIC at once, from the file's own index, in the chromatogram panel, while the index builds; the row makes it earlier (scan index alone, before hashing) and adds the CLI leg | first TIC in about 0.03 s per 7000 scans instead of the whole index; opening reads about 1 KB per scan at the end of the file today, the scan index is a tenth of that |
| 3 | RAW-SCAN-BEFORE-INDEX | a click on the TIC shows the spectrum before the index is ready | one seek and one decode: milliseconds |
| 4 | RAW-XIC-BEFORE-INDEX | an XIC asked before the index is ready is answered straight from the file, on every core, drawn as it fills | about the «decode every scan» time divided by the cores |
| 5 | APP-COLD-READ-EXTERNAL (done in PR 4515, `in_order.rs`) | first opening from a USB or network disk | done: the hashing thread reads the file in order; cold index on a USB exFAT disk 3.6 times faster, 1.4 times the time to read the file in a row |
| 6 | INDEX-RANGES-PARALLEL | the index of one large file is built on every core | index time divided by about the cores, same bytes |
| 7 | RAW-TRAILER-ONCE | (inside the index) the trailer of a scan is read once, only the labels a row needs | most of what is left of the scan table |
| 8 | APP-OPEN-ENTRY | the 1.3 s between the index and the list row | under 0.1 s |
| 9 | RAW-OPEN-BENCH-VENDOR | a table: mzLab against FreeStyle and Qual Browser, same file, same PC (time to TIC, to first spectrum, to first XIC, to a second XIC) | the proof of the claim |

Steps 2 to 4 are what makes mzLab faster than the vendor's programs at the opening itself and keeps its lead afterwards (their XIC re-reads the scans every time; ours comes from the index once it is there). Steps 5 to 8 shorten the wait for the index. Step 9 measures the result on a Windows PC.

Every step keeps the bytes of the `.mzidx` and the three legs (site, app, CLI). A preview value must be the value the index gives later: the TIC of the file's scan index is the maker's TIC the scan table already holds, so the trace does not jump when the index arrives; step 2 pins that in a test.
