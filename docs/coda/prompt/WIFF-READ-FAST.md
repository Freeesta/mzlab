Read docs/coda/BRIEF.md.

# WIFF-READ-FAST: faster and lighter SCIEX reading, same bytes

**Goal.** One chat, one PR, 4 parts that touch the same files (they were separate rows until 11 Dec 2026). Each part's full text (files, measures, done criterion) is in `docs/coda/parti/WIFF-READ-FAST.md`; read it first.

1. **WIFF-SCAN-FAST**: The 64 MB synthetic `.wiff` (`tools/wiff_grande.py`, 6000 scans x 3333 points) is the slowest reader per MB (8.5 s in headless Chromium, `docs/agenti/measurements-speed-raw.md`; `.D` of the same scan count: 53 ms). Make it several times faster with a byte-identical `.mzidx` and mzML.
2. **WIFF-PROBE-LIGHT**: On the site, `M0.probe("sciex")` (`open_probe` in `crates/mzlab-lettori-wasm/src/reading.rs`) builds `blocks` over the whole of sample 0 to learn two facts: a scan whose head version is not 2, and a first MRM block that starts sparse (`scan::sparse_head`). With a heavy sample 0 that costs seconds of reads and decoding that is thrown away. Answer from the heads only.
3. **WIFF-OLE-FAST**: Opening a `.wiff` with many injections (100-200) or a large DAD stream costs thousands of small allocations and reads. Cut them without changing any output.
4. **WIFF-SMRM-MEMORY**: A scheduled MRM sample with hundreds of transitions keeps a copy of the retention-time vector for every transition, and expands out-of-window zeros first. Make memory follow the points actually recorded.

**Read first.** `docs/coda/parti/WIFF-READ-FAST.md`, then the files and area docs each part names.

**Done means.** Every part is done as its own text says, or the PR body closes it with the evidence (already on main, blocked, obsolete). One push when green locally; `python3 tools/pre_pr.py` green.

**Out of scope.** Anything the parts do not name.

**Follow-ups.** Closing step of the brief: `Remove: WIFF-READ-FAST`.
