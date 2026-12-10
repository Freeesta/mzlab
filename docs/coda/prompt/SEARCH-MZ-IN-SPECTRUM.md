Read docs/coda/BRIEF.md.

# SEARCH-MZ-IN-SPECTRUM: is this m/z in the spectrum on screen?

**Goal.** The last paragraph of SEARCH-MZ-WHERE was left out. With a spectrum panel open, a typed m/z (or formula ion) also says whether the spectrum holds it: "in this spectrum: 305.1229 (-1.6 ppm), 12 % of base peak", or "not in this spectrum".

**Scope.** Logic in Rust: a small op of `/api/rawscan` or `/api/specpeak` on the peak table already open (nearest peak within the tolerance, ppm error, percent of base peak). The page shows one more row in the "In the open files" group of `mzlab/web/ricerca-dove.js`; a click moves the spectrum cursor to the peak. Parity site/app/CLI (`spectrum get` or `raw scan` gets the same answer with `--mz`).

**Read first.** The area file under `docs/agenti/` of the code it touches and the files named in the goal.

**Done means.** A test on a synthetic spectrum with a known peak and ppm error; an e2e with a spectrum panel open. `python3 tools/pre_pr.py` green.

**Out of scope.** Product-ion search.

**Follow-ups.** Closing step of the brief.
