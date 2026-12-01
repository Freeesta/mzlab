Read docs/coda/BRIEF.md.

# PEAK-AREA-DEFS: One window, two areas and two S/N from `peak auto-lr` and `peak table`

**Goal.** An agent that reads `area` and a signal-to-noise value from `peak auto-lr`, `peak table --auto` and `peak table --windows` knows from the output itself which quantity it holds; the same window never gives two different numbers under one name.

**Why.** S2: the documented chain finds the peaks with one command and tabulates them with the other. On the same file and the same window the two answers differ by 26 % in area and by 8 times in S/N, and nothing in either output says why. A kinetics or a calibration built on a mix of the two is wrong without any error.

**Read first.** `docs/agenti/for-agents.md` (chain 3); `docs/agenti/quant-targets.md`; `crates/mzlab-core/src/peakq_lrauto.rs`, `peakq_lrauto_json.rs`, `area_unit.rs`; `crates/mzlab-core/src/manint.rs`; `crates/mzlab-cli/src/peaks_auto_lr_cmd.rs`, `manual_table_cmd.rs`.

**Evidence.** Audit of the CLI as an agent on `origin/main` 5c74fbf, `B_MRM-t0.mzML` and `B_MRM-t5.mzML` of `tools/dati_sintetici.py`; re-check before coding.
- Same window of one channel: `peak auto-lr` (and `peak table --auto`) `area` 2297.94 with `below` 479.45 and `area_zero` 13468.98, `sn` 6.13; `peak table --windows` (the windows `--auto` wrote) `area` 1.81849E+03 (2297.94 - 479.45; the trapezoid minus the line, checked by hand: 1818.5), `snr` 50.5.
- Main peak of t5: `snr` 46020.7 in the table, `sn` about 1919 from `peak auto-lr`.
- Row `364.1>152.1,B_MRM-t0` of the table: `area` -8.69658E+02 with `state` `detected`.
- The number formats differ too (`2297.94` and `1.81849E+03`).

**Done means.**
1. Process tests, failing today, on the two files: for every window `--auto` proposes, the value each command calls `area` is the same number, or the two quantities have two names; the same for `sn` and `snr`.
2. No existing key changes meaning silently: a value that stays under its name keeps its bytes; a new quantity gets a new column or key, and the outputs say which baseline and which noise each value uses (a `definitions` entry or columns, the same text as the site shows).
3. A window whose area is negative is not `detected` without a flag: the row says it (`flag`, as `quant targets` does) and the choice is logged.
4. `docs/agenti/for-agents.md` says in one line which command to trust for areas in a series, and `peak table --help` and `peak auto-lr --help` name the definitions.
5. The site shows the same quantities under the same names (parity test on the same bytes). A rename of a saved key is listed in the PR body as a contract change. Guards not raised.

**Out of scope.** The `edges` baseline of the page (EDGES-AREA-ENGINE); the object windows file (PEAK-TABLE-WINDOWS); the peak-shape gates (SHAPE-GATES-OTHER).

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
