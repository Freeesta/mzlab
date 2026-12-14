//! Statistics of the feature table as steps (`table.stats`, `table.pca`, `table.kmd`): Welch/ANOVA with BH, the exploratory PCA and the Kendrick mass defect.
//! The PCA is `mzlab_core::pca` (the route `api/stat/pca`, already in every .wasm); `pca_json` is its entry for the step.
//! Plain matrices in, `stat/1` text out; nothing here changes the table. The p-values and q-values live only in this output (the admin/HR side): no view
//! of the page shows them. A condition with fewer than `MIN_REPLICATES` files refuses the comparison with a reason and no number. Reference of the PCA:
//! `mzlab/statistica.py`; of the KMD: `mzlab/web/kmd-calc.js`. Docs: `docs/agenti/stat.md`.

mod compare;
mod json;
mod kmd;
mod order;
mod special;

pub use compare::{
    benjamini_hochberg, compare, pseudocount, Anova, AnovaRow, Comparison, Row, StatsOpts,
    StatsOut, Warning, FLOOR, NOISE_FACTOR,
};
pub use json::{kmd_json, pca_json, stats_json, write_stats};
pub use kmd::{
    analyse, kendrick, spearman, unit_by_id, units, Ion, KmdOpts, KmdOut, KmdRow, Series, Unit,
};

use crate::samples::Sample;
use mzlab_core::design::{Design, DesignComparison};
use mzlab_core::error::{Error, Result};

pub const SCHEMA: &str = "stat/1";

/// Features x files; a missing or non-positive area counts as not detected.
pub type Matrix = [Vec<f64>];

/// Which condition each file belongs to (`None` = not a sample of any condition), which files are blanks and which condition is the reference.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Layout {
    pub names: Vec<String>,
    pub group_of: Vec<Option<usize>>,
    pub blank: Vec<bool>,
    pub reference: Option<usize>,
    /// Per condition, the re-injections left out of it (`layout_from_design`): reported as `reinjectionLeftOut`. Empty or short = none.
    pub left_out: Vec<usize>,
}

impl Layout {
    /// The files of a condition, in column order.
    pub fn files_of(&self, group: usize) -> Vec<usize> {
        (0..self.group_of.len())
            .filter(|&i| self.group_of[i] == Some(group))
            .collect()
    }
}

/// The layout of a design: conditions by name, sample files by their group, blanks by their type; the reference of the design.
/// A re-injection is not a replicate: it leaves its condition and is counted in `left_out`.
pub fn layout_from_design(samples: &[Sample], d: &Design) -> Layout {
    layout_with(samples, d, false)
}

/// `layout_from_design`; with `mean` the re-injections are folded into their first injection by the caller (`reinjection_bases`), so none is reported as left out.
pub fn layout_with(samples: &[Sample], d: &Design, mean: bool) -> Layout {
    let names: Vec<String> = d.conditions.iter().map(|c| c.name.clone()).collect();
    let cond = |s: &Sample| {
        (s.kind == "sample")
            .then(|| names.iter().position(|n| *n == s.group))
            .flatten()
    };
    let mut left_out = vec![0; names.len()];
    if !mean {
        for g in samples.iter().filter(|s| s.reinjection).filter_map(cond) {
            left_out[g] += 1;
        }
    }
    Layout {
        left_out,
        group_of: samples
            .iter()
            .map(|s| if s.reinjection { None } else { cond(s) })
            .collect(),
        blank: samples.iter().map(|s| s.kind == "blank").collect(),
        reference: d
            .reference
            .as_ref()
            .and_then(|r| names.iter().position(|n| n == r)),
        names,
    }
}

/// The comparisons of a design as pairs `(a, b)` of conditions (`b` against `a`); "every condition against the reference" needs a reference.
pub fn comparisons_from_design(d: &Design, lay: &Layout) -> Result<Vec<(usize, usize)>> {
    let find = |n: &str| {
        lay.names
            .iter()
            .position(|x| x == n)
            .ok_or_else(|| Error::new("error.stats.condition").with("name", n))
    };
    let mut out = Vec::new();
    for c in &d.comparisons {
        match c {
            DesignComparison::Pair(a, b) => out.push((find(a)?, find(b)?)),
            DesignComparison::VsReference => {
                let r = lay
                    .reference
                    .ok_or_else(|| Error::new("error.stats.noReference"))?;
                out.extend((0..lay.names.len()).filter(|&g| g != r).map(|g| (r, g)));
            }
        }
    }
    Ok(out)
}

/// For every re-injection, the column of the first injection of the same sample (same condition and sample ID); `None` for any other file or a re-injection with no such file.
pub fn reinjection_bases(samples: &[Sample]) -> Vec<Option<usize>> {
    samples
        .iter()
        .map(|s| {
            if !s.reinjection || s.sample_id.is_empty() {
                return None;
            }
            samples.iter().position(|b| {
                !b.reinjection
                    && b.kind == s.kind
                    && b.group == s.group
                    && b.sample_id == s.sample_id
            })
        })
        .collect()
}

/// Folds the re-injections of a row into their first injection: the mean of the present (finite, above 0) values of the sample.
pub fn fold_reinjections(row: &mut [f64], bases: &[Option<usize>]) {
    for b in (0..row.len()).filter(|b| bases.contains(&Some(*b))) {
        let vals: Vec<f64> = (0..row.len())
            .filter(|&i| i == b || bases[i] == Some(b))
            .map(|i| row[i])
            .filter(|v| v.is_finite() && *v > 0.0)
            .collect();
        row[b] = if vals.is_empty() {
            0.0
        } else {
            vals.iter().sum::<f64>() / vals.len() as f64
        };
    }
}
