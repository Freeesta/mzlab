Read docs/coda/BRIEF.md.

# CENTROID-SAMPLE-DECODE: profile to centroid without decoding the file twice

**Goal.** Converting a profile mzML to centroids decodes each spectrum once. Today the first pass decodes every spectrum only to keep at most 64 of them for the width estimate.

**Why.** Engine audit (`docs/studies/ENGINE_AUDIT_2026_12.md`, 4.2). `params_of` in `crates/mzlab-core/src/centroids/convert.rs` runs `mzml::parse` over the whole file (base64 and inflate of both arrays of every spectrum) and `Sample::push` keeps a thinned set. The second pass decodes everything again to centroid it. On a profile HR file, decoding is a large share of the conversion.

**Read first.** `centroids/convert.rs` (`params_of`, `Sample`, `mzml_to_centroids_with`), `centroids/index.rs` (`centroid_index`, the same estimate from an index), `mzml.rs` and `mzmlarray.rs` (how a spectrum's arrays are decoded; is there a header-only item or a lazy array), `tests_index.rs`, `tests/` of `file centroid` in the CLI, `docs/agenti/cli-passi-centroid.md`.

**Scope.**
- Measure first on the synthetic 87 MB profile HR mzML (`tools/banco_wasm.py` writes it): native `--profile cli`, time of pass 1 and of the whole `file centroid`. Pass 1 under 15 % of the total: record it in `optimizations-tried.md` and stop.
- Which spectra `Sample` keeps depends on how many profile spectra it has seen (`every`, `seen`), so the kept set must stay exactly the same: the estimate, and so every output byte, depends on it. Two ways, pick by the code: (a) pass 1 reads only the spectrum headers (profile or not), which fixes the kept indices, then decodes only those; (b) the arrays of a spectrum are decoded on demand and pass 1 asks only for the ones `Sample` keeps.
- Parity test: on synthetic profile files of 10, 64, 65, 200 and 1,000 spectra, mixed profile and centroid, the output of `mzml_to_centroids` is byte for byte the output of the old path (keep the old `params_of` in the test module as the reference).
- The same code runs in the site (readers module), the app and the CLI: no new route; check the module sizes from the CI size lines.

**Done means.** Parity test green; the measure before and after in the PR body and one row in `measurements-speed.md`; `python3 tools/pre_pr.py` green.

**Out of scope.** Centroiding on several threads; the noise and background code (`smooth.rs`).

**Follow-ups.** Closing step of the brief.
