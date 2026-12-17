# Tabui: low-resolution MS2 files matched to the TPs by themselves

Architect's study for the owner's request: at low resolution (SCIEX 3200 QTRAP, for now only `.wiff` + `.wiff.scan`) the MS2 files are injections separate from the full scan, each with 2-3 product-ion experiments. Tabui must work out by itself which row (TP, parent, unexpected ion) each one belongs to, show the match, let the user correct it, and report ambiguities and unmatched MS2. Prompts of the DEV chats: `docs/studies/PROMPT_TABUI_MS2_LR/`. Real numbers (m/z, times, sample names): only in the private repository, `scratchpad/consegne/TABUI_MS2_LR_DATI.md` and `scratchpad/tabui_ms2_lr_truth.json`.

## 1. What exists already
- **MS2 pool of a row** (`crates/mzlab-feat/src/legacy/lr/ms2.rs`): `pool` takes, in each `ms2` file, the level-2 scans whose precursor is within `tol_da` of `mz_x` or `mz` and whose time is inside `window(e)` (ms2.rs:62: from the lowest `lo` to the highest `hi` of the row's full-scan cells, ±0.05 min); classes of 0.3 Da, at most 6 fragments; `ms2` notes «shared with the parent» / «parent fragment + Δ». So the match already exists, but it is implicit, row by row, only in `detail`, and nobody sees it.
- **Plan** (`lr/plan.rs:190`, `plan_json`): the `ms2` files are listed apart; `finder-lr.js` opens their index after the columns (`cols = [...p.lc, ...p.ms2]`). The worker's «ms2» phase (`finder-lr.js:100`) is only a message today.
- **File kind** (`finder_base/sample.rs:143`, `kinds`): `ms2` if it has at least 5 level-2 scans and fewer than 20 level-1 scans. An MS2 sample of a `.wiff` already is one.
- **Automatic start** (`TP_Mine/js/20_tpmine.js:273`): with `only` (Tabui opening) it keeps only `full` and `hr`: MS2 files opened in the Data tab stay out until the user presses «Reload from Data».
- **Native `.wiff`**: `wiff::Experiment` has the level and the precursor (`wiff/mod.rs:80`), the polarity comes from the sign of `IS`; the collision energy does NOT enter the index (`wiff/lettore.rs:266`, `wiff/run.rs:60`; `mzmlwrite.rs:281` writes the precursor without `<activation>`), while `metodo/1` has it per experiment (`ce_eV`). The msconvert mzML of the same files carry it.
- **HR** (`finder_base/ms2.rs`, `select`): DDA in the same injection, precursor within 10 ppm and time inside the peak of the same file: a simpler case, not to be copied. Reused instead: `read_scans` (reads the peaks from the index) and `similarity::pair_components` (equal / shifted fragments / common losses, fixed tolerance `TOL_HR` = 0.005 at similarity.rs:9).
- **Level** (`lr/summary.rs:17`): in LR the MS2 do not change the level (5/4).
- **Peaks of a trace**: `lr/peak1d.rs::find_peak` (peak around a time, S/N, edges; already used for MRM) and `mzlab_core::peaks::detect_peaks` (all peaks).

## 2. What the real 3200 files say
Series B of the private repository: `FullMass.wiff` (7 samples, full scan), `MS2.wiff` (3 samples), `MRM.wiff` (13). Each MS2 sample has 2 product-ion experiments (code 11) for the whole run (0-20 min), CE 10 eV, positive; the `.dam` methods of the course have up to 3, and one has the same precursor at three CE.
- The trace of an experiment (TIC of the product scans against time, already in the index: no peak to read) shows the elution of the ion: the apex falls within 0.07 min of the apex of the same m/z in the full scan of the same sampling time. The drift between injections is small but not zero.
- On 6 experiments: 3 aim at ions with a strong full-scan peak that **are not rows of the Dig** (neither candidates nor unexpected); 1 falls 0.2 min after the parent (lighter: in-source fragment or a co-eluting TP); 1 has two peaks (one in the front); 1 has the same m/z as an unexpected row but **no signal** at its time.
- **Today's error**: `pool` attaches 407 noise scans to that row, because one of its cells has a peak 11 min wide and `window` uses the minimum and maximum of all cells. The parent has no MS2 in these files (the tree says «no MS2 of the parent»).

## 3. Model
- **MS2 experiment** = (file, polarity, precursor rounded to 0.1, CE rounded to 0.1 or absent). It is built from the index rows (`Scan.level == 2`, `precursor`, `collision_energy`, `polarity`, `rt`, `tic`): it holds for `ms2` files and also for level-2 scans inside a `full` file (same logic for full scan, MS2 and MRM). Two equal experiments of the same file are merged.
- **Trace** = (rt, tic) of its scans; **peaks of the trace** = `detect_peaks` above S/N 5 and after `rt_min` («Ignore RT before»).
- **Match** (`link`) = experiment + trace peak + row, with Δm/z, ΔRT, drift, state and reason. The scans of a row are those of its matches, inside the edges of the TRACE peak (no longer `window`).

## 4. Matching rules (in order)
1. **Polarity**: an experiment whose polarity differs from that of the series' full files (0 = not stated, counts as equal) is not matched: reason `polarity`.
2. **m/z**: compatible rows = parent, candidates, unexpected (and MS2 targets, §6) with |P − `mz`|, |P − `mz_x`| or |P − m/z read in the table| ≤ 0.5 Da (P = precursor set by the student, who may have written the calculated value or the one read on the spectrum, shifted by +0.14…+0.38). 0.5 Da = Q1 window at unit resolution; constant `PREC_TOL`, shown in the table.
3. **Isotope**: if P is at +1.003 or +2.007 (±0.5) from a stronger row at the same time and no compatible row is closer, state `isotope` (shown, not put in the pool); the pairs of the other trace peaks stay.
4. **Time**: expected time = apex of the row in the full file with the same sampling time as the MS2 file (if present and a peak), else `ref_rt`; plus the drift of the MS2 file. The trace peak is searched with `find_peak(rt, tic, expected, rt_tol_min, 3, 3)`: matched if S/N ≥ 3 and |apex − expected| ≤ `rt_tol_min`.
   Windowed acquisition (IDA, scheduled EPI: fewer than 10 scans of the experiment outside ±`rt_tol_min` from the expected time): the trace has no background to estimate the noise from, so the «peak» is all scans inside ±`rt_tol_min`, with `why` «acquired only around this time».
5. **Drift** of an MS2 file = median of (trace apex − expected time) over the matches with a single compatible row and S/N ≥ 10; applied with at least 2 matches, limited to ±`rt_tol_min`, and reported. It is computed first, then step 4 is redone.
6. **One peak, several rows**: the row with the smaller |ΔRT| (on a tie, smaller |Δm/z|) takes the peak with state `ambiguous` and the list of `alternatives` (D2).
7. **In-source fragment**: a trace peak with P lighter than the parent and apex within 0.5·`rt_tol_min` of the parent apex (the same threshold as `insource` of the rows) does not go to a TP: reason `parent_rt` (D4), unless the compatible row is already marked `insource`/`isf` (then it is matched with state `isf`).
8. **CE**: each CE is an experiment: a row can have several matches, one per CE (D3). Today's `detail.ms2` stays the one of the CE with most scans; the other CE are in `detail.ms2_links`.
9. **Parent**: the matches to the parent give its MS2 (supposed tree, comparison of the products).
10. **Corrections**: the user chooses a row or «none» for a peak; the key is (file name, P ±0.05, CE, apex ±`rt_tol_min`/2): a correction that no longer finds its peak stays listed as `stale`. Corrections beat rules 2-7, never rule 1.
11. **Unmatched** (`unmatched`, one per experiment or per trace peak without a row): `no_row` (no row at that m/z), `no_row_at_rt` (rows at that m/z but at other times), `no_signal` (compatible row but no trace peak at its time: the case of the error in §2), `front` (before `rt_min`), `parent_rt`, `polarity`, `stale`.

## 5. Contract `ms2_links/1`
In the summary of `api.run` (key `ms2_links`, Rust path only) and returned by `relink`:
```
{"schema":"ms2_links/1","prec_tol":0.5,"rt_tol":0.25,
 "experiments":[{"file":"x.mzML","time":45,"polarity":1,"precursor":0.0,"ce":10,"scans":558,"rt":[0.01,20.0],"drift":0.03,
                 "peaks":[{"apex":0.0,"lo":0.0,"hi":0.0,"sn":0.0,"scans":0}]}],
 "links":[{"exp":0,"peak":0,"row":12,"state":"auto|ambiguous|isotope|isf|user","dmz":0.12,"drt":0.03,"alternatives":[34],"why":"..."}],
 "unmatched":[{"exp":1,"peak":null,"reason":"no_signal","rows":[100028],"why":"..."}],
 "parent":{"has_ms2":false}}
```
- `why` and the texts are in English (Tabui has no `lang/` keys). `rows[].ms2` in the summary = number of matches of the row (0 if none). `detail.ms2_links` = the matches of the row with their fragments; `detail.ms2` keeps its shape (scans, precursor, CE, fragments).
- Corrections given to `relink`: `[{"file":"x.mzML","precursor":0.0,"ce":10,"apex":0.0,"row":12|null}]`.

## 6. MS2 targets (D1)
The student acquires an MS2 because they have already seen that ion: if a trace peak has reason `no_row` or `no_row_at_rt`, the aligned table is searched for the row with |m/z − P| ≤ 0.5 and |RT − apex| ≤ `rt_tol_min` (maximum area) and it becomes a row «MS2 target m/z P @ RT» (`kind` `unexpected` with `ms2_target: true`, id from 200001), with the criteria and score of the unexpected rows but without their filter (`max_unexpected`, criteria). With no row in the table it stays `unmatched` with reason `no_feature`. Separately it must be understood why the Dig does not list such strong ions (hint: `lr/rows.rs:274` drops as unexpected every ion within `tol_da` of a hypothesis m/z, even when the hypothesis is at another time): diagnosis in package M3, fix only with the Coordinator's yes.

## 7. Interface (Tabui, English only)
- The MS2 files of the Data tab also enter the automatic start, if the series is not HR.
- LR results: an «MS2 matches» tab with a real `<table>` (file, time, precursor, CE, trace apex, matched row, Δm/z, ΔRT, state as text and badge, reason) and a `<select>` for each peak (rows within ±1.5 Da sorted by |ΔRT|, plus «None: not this ion»). Unmatched ones are in the same table, with the reason. A change calls `relink` (no new Dig) and updates the table, the counts and the open detail.
- Detail of a row: «From F, precursor P, CE c, MS2 peak at t min (Δ from the full scan); matched automatically» with the «Change» button that leads to the `<select>`; with several CE, one spectrum per CE.
- Corrections are remembered in the browser (`localStorage` `qqq.tabui.ms2links`, key = sorted files + parent formula) and written in the exports (JSON: `ms2_links`; Excel: sheet «MS2 matches»).

## 8. Ambiguous cases
| Case | Outcome |
|---|---|
| Two rows at the same m/z and close times (unresolved isomers, candidate + unexpected) | rule 6: the closer one, `ambiguous`, alternatives shown |
| Two peaks in the trace, two isomers | one per row (rule 4) |
| Two peaks, one row | the closer is matched, the other `no_row_at_rt` (or target) |
| Peak at the parent's time, P lighter | `parent_rt` |
| P = isotope of a stronger row | `isotope` |
| Same P, different CE | one match per CE |
| Row with the right P but a flat trace | `no_signal`, no scan in the pool |
| MS2 file without sampling time | expected time = `ref_rt` |
| Different polarity | `polarity` |
| Parent MS2 absent | `parent.has_ms2: false`, the tree already says it |

## 9. Product questions (sent to the Coordinator; the prompts use choice (a))
- D1 MS2 on an ion Tabui does not list: (a) «MS2 target» row with its criteria; (b) only the list of unmatched.
- D2 Two compatible rows: (a) to the closer, marked ambiguous; (b) to none until the user chooses.
- D3 Same precursor, different CE: (a) separate spectra; (b) summed.
- D4 Peak at the parent's time: (a) reported, not attached to a TP; (b) attached.
- D5 Corrections: (a) remembered in the browser for that set of files and exported; (b) session only.
- D6 A matched MS2 with at least 2 fragments explained by the parent (equal or shifted) raises the row to level 3: DECIDED NO. It stays 4/5 with the written proof (`lr/summary.rs`); the ceiling of the `lr` profile of `livelli-1.js` is 4.

## 10. Packages
| Package | What | Depends on |
|---|---|---|
| M0 | Fix of the existing defect: the window of `ms2.rs::window` attaches noise to a row (MS2 scans only near `ref_rt` and only with signal in the trace) | done: window around `ref_rt` and trace-signal check in `ms2.rs`; tests in `lr_dig.rs` |
| M1 | CE of the `.wiff` in the index and in the mzML (`<activation>`) | nothing (parallel to M2) |
| M2 | Engine `lr/ms2link.rs`, pool from the matches, `ms2_links/1`, `relink`, worker | done: `ms2link.rs` and `ms2link/`, `ms2_link`/`relink` in `finder-lr`, `ms2_relink` in the worker; tests `lr_ms2link.rs` and `lr_ms2link_dati.rs`; `finder-lr` 610,796 B (before 587,098) |
| M3 | MS2 targets (§6) and diagnosis of the missing rows | done: `lr/ms2target.rs` («MS2 target» row, `no_feature`), tests `lr_ms2link/target.rs` and `lr_ms2link_dati.rs`; the Dig did not change. Diagnosis: by construction and in synthetic data a small ion at the same m/z as a hypothesis but at another time is neither an isomer (below 10 % or beyond 4) nor unexpected (`rows.rs::unexpected` drops every row within `tol_da` of a known m/z); on real data the outcome must be measured with `finder_lr --diag` (`docs/agenti/mzfinder-ms2.md`) |
| M4 | Interface: start with the MS2, «MS2 matches» tab, corrections, exports, e2e | done: `TP_Mine/js/22_tpmine_ms2.js` (`docs/agenti/mzfinder-ms2.md`), test `e2e_tpmine_ms2_lr.py` |
| M5 | Comparison with the parent as in HR (`pair_components_tol` with 0.5 Da); the proof stays written, the level does not (D6) | done: `lr/ms2sim.rs` (`detail.sim`, `rows[].sim`), `.sim3` tab in the detail, Excel column; tests `lr_ms2sim.rs`, `lr_ms2link/sim.rs`, `e2e_tpmine_ms2_lr.py` |
| M3b | Read m/z, isotope per peak and family reference: the precursor is also compared with the read m/z of the row, the isotope removes only its own peak, an ion split into two centroids votes once per file | done: `ms2link/rules.rs`, `famalign.rs`; tests `lr_ms2link/mz.rs`, `famalign_lr.rs`, `lr_ms2link_dati.rs` |

## 11. Traps
- The name of the course compound, its TPs and their m/z do not go in the public repository: tests with real data read the truth from `scratchpad/tabui_ms2_lr_truth.json` of the private repository and skip without `MZLAB_DATI`.
- `finder-lr` stays under 800,000 B (610,796 B after M2) (`tools/build_feat_wasm.sh`), the engine under 1,703,936 B with the margin for DEV-09/10/11 of the formats study (M1 adds a few hundred bytes: measure them).
- `tests/golden/finder_lr_contratto.json` compares the keys of `detail`: new keys (`ms2_links`) are removed in the test like `specificity`.
- Functions ≤ 80 lines, a test module in a file of its own (`#[path]`), never `cargo fmt` on the whole repository.
