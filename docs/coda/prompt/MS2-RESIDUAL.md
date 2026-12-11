Read docs/coda/BRIEF.md.

# MS2-RESIDUAL: what is left of an MS2 after a reference is taken away

**Goal.** From an MS2 spectrum subtract one reference spectrum (a library hit, the spectrum of the parent compound, or another scan of the file) and show the remainder: which peaks are explained by the reference, which are shared but stronger than the reference explains, which are left. The remainder can be sent to the library search. For chimeric spectra and for transformation products read against their parent.

**Why.** mzLab measures purity and co-isolated ions (`spectra.chimeric`) and deconvolves in batch (`crates/mzlab-feat/src/attributio/ms2_engine/deconv.rs`), but the user cannot take one component away and look at the rest. Idea 4b of `docs/studies/CROSS_FIELD_IDEAS_2026_12.md` (CLEAN of radio astronomy: subtract the dominant source, keep the residual map visible).

**Read first.** `docs/agenti/libraries.md` (matched peaks, shifted pairs), `docs/agenti/study-spectra.md` (chimeric arm, what deconvolution loses), `docs/agenti/levels.md`, `mzlab/web/spettro-confronto.js`, `docs/agenti/wasm-caps.md`.

**Scope.**
- Rust: match peaks within the tolerance (direct, and shifted by the precursor difference when asked); scale the reference by one non-negative factor fitted on the matched peaks (the factor and the peaks used are in the output; `--set scale=` fixes it by hand). Each query peak gets a class: `explained`, `shared` (matched, more than `shared_ratio` times the scaled reference: kept in the remainder with only the excess, and marked), `left`. Nothing is silently set to zero: the remainder lists every peak with its class and both intensities. Output also `left_fraction` of the total intensity; under `min_left` (default printed) the search on the remainder is not offered, the user can still ask for it.
- CLI: `spectrum residual QUERY --minus REF` with `--json` (new schema `residual/1`), agent catalogs. Site and app: an entry on a library hit and on the compare card, a second spectrum under the first with the three classes drawn apart, "Search the remainder"; text through `lang/` keys. State in the panel that fragment ratios change with instrument and collision energy.
- Parity test on synthetic spectra: a 1:1 mix of two invented compounds with one shared fragment, a parent and a shifted product, a pure spectrum (remainder near empty).

**Done means.** The three synthetic cases give the expected classes, same bytes in site, app and CLI; the module that takes the code stays inside the per-PR `.wasm` rule (put it in a module with room; a new module needs the owner); `python3 tools/pre_pr.py` green.

**Out of scope.** Iterating automatically over several components; changing library scores or confidence levels from a remainder; MSn above MS2.

**Follow-ups.** Closing step of the brief.
