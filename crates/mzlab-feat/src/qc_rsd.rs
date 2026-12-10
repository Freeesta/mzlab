//! The QC RSD of a row: the relative standard deviation (%) of its area, height and normalised area over the `qc` files, and the number of QC files
//! that count. `cv_percent` is the one function the filter rule `qc_cv_max` and the opt-in export columns share, so the two never disagree.

use crate::aligned::Aligned;
use crate::export::Ctx;
use crate::norm::{measured, Method};
use crate::samples::Sample;

/// Sample standard deviation over the mean, in %; `None` with fewer than two values or a mean that is not positive.
pub fn cv_percent(a: &[f64]) -> Option<f64> {
    if a.len() < 2 {
        return None;
    }
    let mean = a.iter().sum::<f64>() / a.len() as f64;
    let var = a.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (a.len() - 1) as f64;
    (mean > 0.0).then(|| 100.0 * var.sqrt() / mean)
}

/// The files of kind `qc`, in the order of the table.
pub fn qc_files(samples: &[Sample]) -> Vec<usize> {
    (0..samples.len())
        .filter(|&k| samples[k].kind == "qc")
        .collect()
}

/// The values of one row; `None` is an empty cell (fewer than two QC files with a peak, or no normalisation for `norm`).
pub struct QcRsd {
    pub area: Option<f64>,
    pub height: Option<f64>,
    pub norm: Option<f64>,
    /// QC files with a peak in the row.
    pub n: usize,
}

/// Does the view of `c` normalise the areas?
pub fn has_norm(c: &Ctx) -> bool {
    c.view.is_some_and(|v| !matches!(v.method, Method::None))
}

/// The QC RSD of `row` over the files `qc`: the cells are the ones `norm::measured` reads (the filter's), the heights and normalised areas of those cells.
pub fn of_row(c: &Ctx, qc: &[usize], row: usize) -> QcRsd {
    let t: &Aligned = c.table;
    let cells: Vec<usize> = qc
        .iter()
        .copied()
        .filter(|&k| measured(t, row, k).is_some())
        .collect();
    let area: Vec<f64> = cells.iter().filter_map(|&k| measured(t, row, k)).collect();
    let height: Vec<f64> = cells
        .iter()
        .map(|&k| f64::from(t.height[row * t.n_files + k]))
        .collect();
    let norm: Vec<f64> = cells
        .iter()
        .filter_map(|&k| c.area(row, k))
        .filter(|v| v.is_finite())
        .collect();
    QcRsd {
        area: cv_percent(&area),
        height: cv_percent(&height),
        norm: if has_norm(c) { cv_percent(&norm) } else { None },
        n: cells.len(),
    }
}

/// The header cells of the QC columns: `qc_rsd_area`, `qc_rsd_height`, `qc_rsd_norm` (only with a normalisation) and `qc_n`.
pub fn head(c: &Ctx) -> Vec<String> {
    let mut h: Vec<String> = ["qc_rsd_area", "qc_rsd_height"].map(String::from).to_vec();
    if has_norm(c) {
        h.push("qc_rsd_norm".into());
    }
    h.push("qc_n".into());
    h
}

/// The values of one row in the order of `head`; `None` is an empty cell.
pub fn cells(c: &Ctx, qc: &[usize], row: usize) -> Vec<Option<f64>> {
    let q = of_row(c, qc, row);
    let mut v = vec![q.area, q.height];
    if has_norm(c) {
        v.push(q.norm);
    }
    v.push(Some(q.n as f64));
    v
}
