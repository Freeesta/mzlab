Read docs/coda/BRIEF.md.

# GOLDEN-CHECK-LENGTHS: the golden comparison misses lost traces

**Goal.** `tools/golden.py --verify` fails when a result loses a trace, a pair or a whole entry, and the parity tests that pair rows with `zip` fail when one side has fewer rows.

**Why.** Audit C, tests that cannot fail, on origin/main `fef1f149`:
- `tools/golden.py:276-303` `check()` pairs `xic`, `chromatograms` and `entropy_pairs` with `zip`, which stops at the shorter list; `n_scans` and `kind` are never compared.
- `tests/test_golden.py:11-18` calls it with `--skip-missing`, and line 278 then compares only `set(old) & set(new)`: a result that disappears is not reported, the synthetic ones included (they can never be legitimately missing).
- Probe (calling `golden.check(new, old, skip_missing=True)` on copies of the golden): no difference is reported with the `xic` list of `sintetico_FullScan` emptied, the `chromatograms` of `sintetico_MRM` cut from 2 to 1, the `entropy_pairs` of `sintetico_MS2` emptied, or the whole `sintetico_MRM` result removed; a +1 % change of one area is reported.
- The same pattern in wasm-against-native tests: `tests/test_read_estimate_wasm.py:42`, `tests/test_stima_detect_wasm.py:42`, `tests/test_raw_info_wasm.py:66` (and its `raw_iso`, `scan`, `xic`, `spec_peak`, `sum` siblings) loop over `zip(wasm_rows, native_rows)` with no length check.

**Read first.** `tools/golden.py` lines 240-310 only; `tests/test_golden.py`; `docs/agenti/test.md` (golden files). Find the pairs with `grep -n 'in zip(' tests/test_*_wasm.py tools/golden.py`.

**Done means.**
- `check()` compares the lengths of every paired list before pairing, compares `n_scans` and `kind`, and with `--skip-missing` ignores only the results that need an example file that is absent: a synthetic result missing on either side is an error.
- The paired loops of the listed tests use `zip(..., strict=True)` or assert equal lengths first.
- New pytest: the four mutations of the probe above each make `check()` report a difference; it fails on `fef1f149` (0 reported) and passes after. Mutate copies in memory: the golden file itself is not edited.
- If the stricter check finds a real difference in the current golden or in a parity test, do not regenerate the golden to hide it: report the entry and both values in the PR body and add a follow-up row.
- `python3 tools/pre_pr.py` green; the golden file is regenerated only with its tool and only if its format must carry a new field.

**Out of scope.** The Rust golden tests (`crates/*/tests/golden`), tolerances (`TOL_MZ`, `TOL_ENT`), new golden entries.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
