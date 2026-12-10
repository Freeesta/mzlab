Read docs/coda/BRIEF.md.

# ISO-FIT-FROM-FILE

**Goal.** Today an agent runs `spectrum get FILE --rt T --json > s.json` then `ion fit s.json --set formula=...`. Add the one-step form in `crates/mzlab-cli/src/ion_fit_cmd.rs`: when the positional is a data file (not `.json`/`-`), read the spectrum with the same code `spectrum get` uses (`--rt`, `--scan`, `--ms-level` under `--set` to stay inside the 32,000 B catalog guard) and pass its points to `mzlab_core::isofit::fit_text`. Same bytes as the two-step form (test in `ion_fit_cmd_tests.rs` on a synthetic file from `tools/dati_sintetici.py`); CLI only, the site and the app already hold the spectrum.

**Read first.** The area file under `docs/agenti/` of the code it touches and the files named in the goal.

**Done means.** The test is green, `docs/agenti/isotope-fit.md` and `cli.md` say it, and the compact listing is still under the guard.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
