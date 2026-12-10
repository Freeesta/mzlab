Read docs/coda/BRIEF.md.

# KINCLASS-TEST-TIMES

**Goal.** # KINCLASS-TEST-TIMES: give the kinetic-class parity tests a real time
**Goal.** `tests/test_kinetic_class_wasm.py` and `tests/test_kinetic_class_schema.py` set only `time_min` on the samples rows, but `samples/1` is read from `time` + `time_unit` (`mzlab_core::samples::from_json`). So the treated file has no time and every row comes out `background` with an empty series (seen while building `tests/test_trend_wasm.py`, which sets both). The byte parity still holds, but the test never exercises the classes it claims to cover.
**Do.** Set `time` (and `time_min`) on the T0 and treated rows. Assert that at least one row has a non-empty `times` and that the condition lists the treated file under `treated`, not `ignored_no_time`. Check the e2e card test `tests_e2e/e2e_flow_kinclass_card.py` for the same pattern.
**Done means.** Both tests pass with a treated point at 10 min. `python3 tools/pre_pr.py` green.
**Out of scope.** Changing the classes or the reader.

**Read first.** The area file under `docs/agenti/` of the code it touches and the files named in the goal.

**Done means.** A test proves it. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
