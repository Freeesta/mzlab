# External audit of the raw readers, checked point by point (9 Dec 2026)

An outside report on the readers of `.raw` files (Thermo files and Waters folders), written on v1.0.1, was checked on `main` by measurement. Verdicts below; every number is from synthetic files or from public repository files (MetaboLights, PRIDE), native build, 4 vCPU.

| # | claim | verdict | what was done |
|---|---|---|---|
| 1 | In the site, `ExternalReader` has no `scan_extra` and the engine has no `precursori`: every MSn scan of a Thermo `.raw` is written as CID, without isolation offsets, charge, energy, trailer | **true**. Synthetic Orbitrap DDA run: mzML through the session 1,417,181 B, from the linked reader 4,282,655 B | fixed, PR #4540 (`transport/extra.rs`, protocol 3, `external_parity.rs` in CI) |
| 2 | `external_thermo.rs` and the session tests never run in CI | **true** (private data, and a feature no job turns on) | `crates/mzlab-lettori/tests/external_parity.rs` runs in CI on synthetic files |
| 3 | `openmassspec-core` inside `vendor/opentfraw` drags `miniz_oxide`, `serde`, `thiserror` into `thermo.wasm` (-80 to -150 KB if removed) | **false as weight**. By the name section of the module: `openmassspec_core` 1,421 B, `serde` 878 B, `miniz_oxide` 44 B. The linker already drops what is not called. It costs build time only | nothing |
| 4 | `crate-type = ["cdylib", "rlib"]` turns LTO off for the site modules | **true, already known** (`docs/agenti/wasm-potential.md` §10; not adopted for the engine: XIC slower in Chromium) | adopted for the readers modules only, where it was never measured: -6 to -9 % after wasm-opt, same speed in Node, same bytes out (PR #4642) |
| 5 | SRM files of a TSQ open 10-20x slower: O(K^2) in `v66_q1_by_event`, linear search per event in v63, double `SrmFromScans` | **not confirmed**. Six public TSQ files open in 4-24 ms; open plus every SRM trace under 80 ms, with one wrap or two | nothing |
| 6 | Orbitrap profile decode does two f64 divisions per point; `inv * (bb + c * inv)` would halve them | true as a description; the rewrite **changes the last bits of every m/z** (not the same arithmetic), so it breaks the pinned hashes and the equality with the vendor library for no gain in results | not adopted |
| 7 | Waters: the check before the index decodes every point with `powi` and throws it away, then the read decodes again | **true**. Three public folders: index 17-26 ms of a 23-35 ms read | fixed: bit tests only in the check, powers of two from their bits; index 4.0-7.0 ms, read 9.3-15.0 ms, same points bit for bit on the 10 public folders (PR #4642) |
| 8 | Building the `.mzidx` of a `.raw` reads the trailer three times and round-trips XML per scan | **true**, already taken: PR #4515 (THERMO-TABLE-FAST) and row RAW-TRAILER-ONCE | nothing here |
| 9 | Provisional TIC waits for a full `RawReader::open` | already taken: PRs #4502, #4516, #4531 | nothing here |
| 10 | Desktop converts every opened `.raw` to mzML in the background | true; **owner decision: it stays** | nothing |
| 11 | Waters, Bruker, Agilent LC/MS, Shimadzu in the site go through an mzML in OPFS (about twice the space) while the modules already have sessions | **true** (`docs/agenti/parity.md`, "Direct reading without mzML": to do) | row SITE-READ-DIRECT |
| 12 | Triple buffering over `mmap`, single-thread index on the desktop | partly taken: rows INDEX-RANGES-PARALLEL, APP-COLD-READ-EXTERNAL | nothing here |

After the merge of `main`, the new CI test of point 2 also caught `Header::no_ms1` (PR #4496) missing from the session header: fixed in the same PR #4540.

Rows added to the queue: EXT-ROW-EXTRA, SITE-READ-DIRECT.
