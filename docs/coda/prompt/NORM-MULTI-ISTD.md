Read docs/coda/BRIEF.md.

# NORM-MULTI-ISTD: several internal standards, nearest by RT, proposed standard

**Goal.** New normalisation methods beside `none`, `sum`, `median`, `istd`: `istd_nearest` (several standards; each row takes the factor of the standard nearest in RT, or one named per RT window) and `median_centred` factors (factors divided by their median, so the scale stays near the raw areas). A read-only proposal of standards ranks rows by detection rate across files and QC CV.

**Why.** Today one standard serves the whole run (`norm.rs`, `Method::Istd`). mzmine 4.11 added standard modes, standard choice by alignment rate and median-centred factors.

**Read first.** `crates/mzlab-feat/src/norm.rs`, `crates/mzlab-feat/src/view.rs` (`normalize` in the view spec), `crates/mzlab-feat/src/samples.rs` (`istd` flag), `crates/mzlab-feat/src/qc.rs`, `docs/agenti/mzfeat-table.md`.

**Scope.**
- New `Method` variants; `istd` keeps its bytes. Every row records which standard and factor it used (evidence), and a file with no standard peak is listed, never silently scaled by 1.
- `table normalize-propose T.mzfeat --json` (or a flag of an existing table command, whichever the catalog allows): candidates with detection rate, QC CV, RT; the user chooses. Nothing applied automatically.
- Site and app: method choice in the existing normalise control; parity test on a synthetic table with two standards at different RT.

**Done means.** Tests: nearest-RT assignment, median centring, missing standard reported; old methods unchanged bytes; guards untouched. `python3 tools/pre_pr.py` green.

**Out of scope.** PQN and batch-drift (QC-RLSC) correction: separate rows if wanted.

**Follow-ups.** Closing step of the brief.
