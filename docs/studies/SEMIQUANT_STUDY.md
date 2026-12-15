# Standard-free semi-quantification: study (December 2026)

Task `SEMIQUANT-STUDY`. Study only: no code. The owner said yes on 9 December 2026 (Gemini idea 4, after the first three). Next rows: `SEMIQUANT-ENGINE`, `SEMIQUANT-REPORT`.

## The question

In non-targeted work there is often no standard for a feature. Electrospray response changes by two to three orders of magnitude between compounds, so an area is not a concentration. Published models predict the *ionisation efficiency* (IE) of a compound and turn an area into a concentration estimate. The error is real: about 2 to 6 times for structure-based models. The output must say so every time.

## Models looked at

| model | input | how it predicts | error reported | can mzLab use it |
|---|---|---|---|---|
| MS2Quant (Sepman et al., Anal. Chem. 2023, CC BY 4.0) | MS2 spectrum, via SIRIUS and CSI:FingerID fingerprints, plus eluent descriptors | xgbTree regression of log IE, then a calibration against one reference compound | test RMSE 0.80 log units (6.3 times); on 39 NORMAN compounds: median 4.0, geometric mean 4.5, mean 7.4 times | **No, not as is.** It needs SIRIUS fingerprints, which are not computable in Rust here. The R package at github.com/kruvelab/MS2Quant showed no licence file when read, so code and weights must not be copied until the authors confirm a licence. |
| Structure-based IE models of the same group (Liigand et al., 2020, and earlier) | structure (SMILES), eluent pH and organic fraction | random forest or linear model on 2D descriptors | to verify in the paper before the engine row starts; the group reports "a few times" for structure-based models | **Yes in principle**, if the structure is known and the training data have a licence that allows redistribution of the fitted coefficients. |
| User-fitted model on the user's own standards | descriptors of the standards the user has | ridge regression in log space | reported by the fit itself (leave-one-compound-out) | **Yes.** No outside data, no licence question. Only works when the user has enough standards that cover the chemistry. |

Numbers in the MS2Quant row come from the open-access paper. The training set there has 1,191 compounds and 6,049 data points from 13 data sets; the split is grouped by InChI so no compound is in both train and test.

## Descriptors mzLab can compute in Rust today

`mzlab-feat` already has Crippen-type descriptors for the RT-logP check (`chem/descriptors.rs`, `rt_descriptors_json`): logP, TPSA, H-bond donors and acceptors. Molecular mass, formal charge and element counts come from the formula. Eluent organic fraction at the retention time comes from the gradient the user gives (or the file method, when the reader has it). pKa is not available in the engine. Fingerprints from MS2 are not available.

## Recommendation

Two tiers, both inside the engine, both with a visible interval.

1. **Tier 1, structure known** (a library hit, a suspect hit, a drawn structure). Linear model of log response on a small set of descriptors (logP, TPSA, H-bond counts, mass, charge, organic fraction at RT). Coefficients are a small data file with its source, licence and training-set size stored beside it. Train only on data whose licence allows it (open-access supplements, CC0 or CC BY); record each source. Prefer a model that is easy to read over a tree ensemble: the user can see why a number moved.
2. **Tier 2, anchor on the user's standards.** When the run has calibrated analytes, shift the model in log space by the median residual of those analytes (this is the "reference compound" step of MS2Quant, but with several compounds). The interval then comes from the residual spread of the user's own standards, widened if there are fewer than five.

Not recommended now: an MS2-only route. It needs a fingerprint predictor. If the owner later wants it, the clean way is a file bridge: import the CSI:FingerID fingerprints that SIRIUS wrote (this joins the "SIRIUS 6 file bridge" proposal of the audit). mzLab would not run SIRIUS.

## How the output says it is an estimate

- Every key carries `estimate`: `conc_estimate`, `conc_estimate_low`, `conc_estimate_high`, `conc_estimate_factor` (the times-or-divide factor), `conc_estimate_model` (name and version of the coefficient file), `conc_estimate_domain` (`inside` or `outside`), `conc_estimate_unit`.
- The interval is a 90 % interval from grouped cross-validation (never from the training fit). The log keeps the rule.
- If a descriptor lies outside the training range, the value is still shown, marked `outside`, with the interval widened by a stated rule. The user decides.
- It never lands in a column of a calibrated concentration. A calibrated value and an estimate cannot be mixed in one column.
- Out of scope, by the owner's rule: biological interpretation and any import of service-lab Excel tables.

## Validation on public data

- Hold out by compound (InChI), never by data point.
- Public set: the 39 NORMAN suspects of Sepman et al. 2023 (supplement of an open-access paper). Check the licence of the supplement table before use; if it is not reusable, use a smaller hand-made set of published values and say so.
- Targets for the PR: median fold error at most 4 on the hold-out; 90 % intervals cover 80 to 95 % of the hold-out compounds. If the numbers are worse, publish them anyway: the user decides.
- Unit tests on synthetic descriptors with answers computed by hand, including a constant column, a missing descriptor and one standard only.

## Open points before coding

- Licence of the MS2Quant code and of every training table: confirm, record, then decide what the coefficient file may contain. This is step 0 of `SEMIQUANT-ENGINE`. If no table can be redistributed, ship Tier 2 only (the user's own standards) and say that in the help.
- The Liigand 2020 error figures and descriptor list: read the paper at the start of the engine row. This study did not rely on them.
- pH of the eluent is a model input in the literature. Ask for it as a parameter with a printed default.

## Refined rows

**SEMIQUANT-ENGINE.** Step `quant.semi_estimate` and CLI route `quant semi` (with `--json`, `--dry-run` that prints the model, domain and parameters). Inputs: a feature table with a structure (SMILES) or formula column, areas, optional standards for Tier 2, eluent parameters. Rust only; parity of site, app and CLI byte for byte on synthetic data. Step 0: licence record of every source. Done means: validation numbers in the PR, coverage of the interval, `.wasm` growth inside the rule or a lazy module, `python3 tools/pre_pr.py` green.

**SEMIQUANT-REPORT.** Show the estimate and its interval in the feature table and the TP card, with an "estimate" mark and a hover that names the model and the domain flag; exports (CSV, mzTab, report) carry all keys above; texts through `lang/` keys; e2e on synthetic data. Never one number without its interval.
