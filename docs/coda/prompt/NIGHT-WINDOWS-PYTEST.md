Read docs/coda/BRIEF.md.

# NIGHT-WINDOWS-PYTEST: the Windows pytest jobs of the nightly go green

**Goal.** Six pytest tests fail on the Windows runner of the nightly and are also red on the main nightly (run 46412033968, then the run after `test_install_sh.py` was fixed): `tests/test_cli_prebuilt.py` (`test_newest_build_is_downloaded_verified_and_its_path_printed`: the mode check `33206 & 73`; `test_verify_run_executes_the_file_and_reports_the_commit` and `test_verify_run_binary_of_another_commit_exits_7_and_is_deleted`: `WinError 193`, a fake shell-script binary executed natively), `tests/test_controlla_coda.py::test_a_prompt_without_a_required_section_fails` (`WinError 3`, a path), `tests/test_parita_pack.py::test_unusable_names_and_part_sizes_are_refused_alike` (`err.pack.path` case) and `tests/test_parent_wasm.py::test_parent_card_through_wasm_equals_the_cli_and_the_app_fixture` (`adduct_rt_name_ms2`).

**Why.** The nightly is the only place Windows is tested; a red that is always there hides a new one. No skip, no xfail: the same assertions, run properly on Windows.

**Read first.** `docs/agenti/test.md`, the failing tests, the job logs of the nightly (Windows halves a and b), and how `tests/test_install_sh.py` solved the same class of problem (Git Bash, POSIX paths, wrapper scripts).

**Done means.** 1. Each test is green on the Windows runner for the right reason (the cause fixed in the test harness or, if the code is wrong on Windows, in the code). 2. The nightly Windows pytest jobs run green; show the run in the PR body. 3. Linux and macOS behaviour is unchanged.

**Out of scope.** The e2e and browser jobs; the `completa` shards.

**Follow-ups.** Closing step of the brief: delete your row and this file; delete your id from the `needs first` cells; name each concrete follow-up in the PR body and add its row and prompt.
