Read docs/coda/BRIEF.md.

# TEST-NEVER-RUN: two checks that no CI job ever runs

**Goal.** The RDKit reference of the transformation sites and the independent reader of the `.xlsx` writer are checked in CI on every run, without a dependency CI does not have.

**Why.** Audit C, tests that cannot fail, on origin/main `fef1f149`:
- `tests/test_interp_riferimento.py:10` starts with `pytest.importorskip("rdkit")`; no workflow installs rdkit (`grep -rn rdkit .github/workflows` is empty), so the file is skipped in every job. Behind the skip it is broken: line 21 runs `cargo test ... -p mzlab-feat --features interp --test posizioni_riferimento`, and that target does not exist (`cargo test --release -p mzlab-feat --features interp --test posizioni_riferimento --no-run` ends with `no test target named 'posizioni_riferimento'`, exit 101; the file is `crates/mzlab-feat/tests/positions_reference.rs`). The classes of sites for `+O`, `-CH2`, `-2H` are therefore compared with nothing.
- `tests/test_xlsx.py:46` `test_xlsx_openpyxl_reads_it` starts with `pytest.importorskip("openpyxl")`; the `test` extra of `pyproject.toml` has no openpyxl and no workflow installs it, so the only check of the xlsx writer by a reader that is not ours never runs.
- Neither is in the documented list of deliberate skips (`docs/agenti/test.md:30`; `tests/test_mol_draw_file.py:55` is, in `docs/agenti/mol-draw.md:45`).

**Read first.** `docs/agenti/test.md` lines 25-35; `tests/test_interp_riferimento.py` (40 lines); `tools/interp_reference.py`; `crates/mzlab-feat/tests/positions_reference.rs`; `tests/test_xlsx.py:1-50`; `pyproject.toml` (`test` extra).

**Done means.**
- Sites: the RDKit answers of `tools/interp_reference.py` for its SMILES list are committed as a golden file written by that tool (regenerated with it, never by hand). The Rust side is compared with the golden in every CI run without RDKit; the live RDKit comparison stays as an optional leg that also checks the golden is current. The cargo target name is right. If Rust and RDKit disagree on a molecule once the test runs, do not change the engine here: list each case (SMILES, transformation, both answers) in the PR body and add a follow-up row.
- xlsx: openpyxl joins the `test` extra (a test-only dependency, nothing shipped), or the check is rewritten with the standard library plus `lxml` already in the extra; either way it runs in `pytest-shard`.
- A pytest guard lists the `importorskip` names of `tests/` and fails when one is neither installed by the `test` extra nor in a short allow-list with a reason (rdkit live leg, private data).
- Proof in the PR body: the CI log lines showing both tests collected and passed (today: skipped).
- No test skipped, disabled or quarantined. `docs/agenti/test.md` updated; `python3 tools/pre_pr.py` green.

**Out of scope.** The wasm legs (row `PYTEST-WASM-SKIP-CI`), the e2e scripts (row `E2E-SKIP-COUNTS-GREEN`), changes to the site-class rules.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
