Read docs/coda/BRIEF.md.

# LIB-JS-FALLBACK: the JavaScript library engine scores differently from Rust

**Goal.** A library search gives the same hits and scores whichever engine answers, or the page says plainly that the engine could not start; never a second, different set of scores shown as the same thing.

**Owner decision (before launch).** Choose one: (a) remove the JavaScript engine of the libraries and show the engine error with a retry (the wasm engine is the only one); (b) keep it and make it equal to Rust (cleaning, peak limit, tolerances), with a numeric parity test. The audit recommends (a): rule "all logic in Rust", and (b) keeps two implementations to maintain.

**Why.** Audit C, S1 (same input, different numbers), on origin/main `fef1f149`:
- `mzlab/web/libreria-worker.js:30-36` `topPeaks` keeps the 100 most intense peaks as Float32, with no cleaning; `:107-114` `matchPeaks`, `:115-120` cosine, `:122-137` entropy similarity, `:138-145` score, `:150-162` `searchIndex`, `:182-193` modified cosine, `:196-218` analogues; fragment tolerance in Da only.
- Rust: `crates/mzlab-lib/src/clean.rs` (`CleanOpts::default`: precursor removal 1.6 Da, noise 0.01, centroid 0.05 Da, 500 peaks) applied to the library (`build.rs:113`) and to the query (`search.rs:43`); scores in `scores.rs:52-110`; ppm tolerance supported.
- The JavaScript path answers when the engine died twice in a minute (`mzlab/web/libreria-corpo.js:34`, notice `lib.err.fallback`), with `?libjs=1`, or when the page does not allow wasm (`libreria-worker.js:402-407`).
- Test: `tests_e2e/e2e_libreria_wasm.py:118-135` checks only that both paths rank the same first name; `tests/test_libreria.py` runs the JavaScript alone.

**Read first.** `docs/agenti/libraries.md`; `mzlab/web/libreria-worker.js` lines 400-410 and 690-705 (which command goes to which engine); `mzlab/web/libreria-corpo.js:20-45`.

**Done means.** With choice (a):
- The worker has no parser and no score in JavaScript; a search or import without the engine answers with an error key the page shows with "retry" (the existing restart path), and Diagnostics logs the cause.
- Old `MZL1` libraries are still converted once by the engine (existing migration); a library that cannot be converted stays listed with its reason.
- `e2e_libreria_wasm.py` asserts the error path instead of the fallback; `tests/test_libreria.py` cases that test scores move to `crates/mzlab-lib` tests with the same expected values or are removed with the reason in the PR body. No test is skipped.
- Startup weight and the worker file shrink: numbers in the PR body.

With choice (b) instead: a test that runs both engines on the same synthetic library and queries and asserts equal hits and scores to 1e-6; it fails on `fef1f149`.

**Out of scope.** Leftover files of an interrupted import (`LIB-IMPORT-LEFTOVERS`, in row `AUDIT-C-LOW`), the `.mzlib` format, the folder libraries.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
