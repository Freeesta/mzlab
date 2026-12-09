//! The score of one trial of `estimate --optimize`: five printed components of the table a trial made (rows, peaks with a good shape, isotope groups,
//! rows found in a blank, QC CV) and the weights that put them together. Nothing is hidden in one number: the components are in the answer.

use mzlab_feat::norm::measured;
use mzlab_feat::qc_rsd::cv_percent;
use mzlab_feat::quality::{Q_POINTS, Q_SHAPE, Q_SNR};
use mzlab_feat::table::Aligned;

/// Weights of the score, 1 by default; `0` leaves a component out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Weights {
    pub rows: f64,
    pub shape: f64,
    pub iso: f64,
    pub blank: f64,
    pub cv: f64,
}

pub(crate) const NAMES: [&str; 5] = ["rows", "shape", "iso", "blank", "cv"];

impl Default for Weights {
    fn default() -> Self {
        Weights {
            rows: 1.0,
            shape: 1.0,
            iso: 1.0,
            blank: 1.0,
            cv: 1.0,
        }
    }
}

impl Weights {
    /// `rows=2,blank=0.5`: the names of `NAMES`, numbers from 0 up; the others keep 1.
    pub(crate) fn parse(text: &str) -> Result<Weights, String> {
        let mut w = Weights::default();
        for item in text.split(',').filter(|s| !s.is_empty()) {
            let bad = || {
                format!(
                    "--weights takes NAME=NUMBER with NAME one of {}, not {item}",
                    NAMES.join(", ")
                )
            };
            let (k, v) = item.split_once('=').ok_or_else(bad)?;
            let v = v
                .parse::<f64>()
                .ok()
                .filter(|v| v.is_finite() && *v >= 0.0)
                .ok_or_else(bad)?;
            match k {
                "rows" => w.rows = v,
                "shape" => w.shape = v,
                "iso" => w.iso = v,
                "blank" => w.blank = v,
                "cv" => w.cv = v,
                _ => return Err(bad()),
            }
        }
        Ok(w)
    }

    pub(crate) fn list(&self) -> [(&'static str, f64); 5] {
        [
            ("rows", self.rows),
            ("shape", self.shape),
            ("iso", self.iso),
            ("blank", self.blank),
            ("cv", self.cv),
        ]
    }
}

/// What a trial's table shows. `blank` and `cv` are `None` without a blank file or without two QC files with a peak in a row.
#[derive(Clone, Debug)]
pub(crate) struct Parts {
    pub rows: usize,
    /// Share of the rows whose peaks passed the shape, S/N and points gates.
    pub shape: f64,
    /// Share of the rows in an isotope group of the averagine test.
    pub iso: f64,
    /// Share of the rows with a peak in a blank file.
    pub blank: Option<f64>,
    /// Median over the rows of the QC RSD (%) of the area.
    pub cv: Option<f64>,
}

/// The components of `t`; `roles[k]` is the kind of file `k` (`blank`, `qc`, `sample`).
pub(crate) fn parts(t: &Aligned, roles: &[String]) -> Parts {
    let n = t.len();
    let share = |count: usize| if n == 0 { 0.0 } else { count as f64 / n as f64 };
    let gates = Q_SHAPE | Q_SNR | Q_POINTS;
    let good = (0..n)
        .filter(|&r| t.meta.len() != n || t.meta.get(r).qreason & gates == 0)
        .count();
    let iso = if t.iso.is_empty() {
        0
    } else {
        t.iso.group.iter().filter(|&&g| g != 0).count()
    };
    let of =
        |kind: &str| -> Vec<usize> { (0..roles.len()).filter(|&k| roles[k] == kind).collect() };
    let (blank, qc) = (of("blank"), of("qc"));
    let in_blank = (0..n)
        .filter(|&r| blank.iter().any(|&k| measured(t, r, k).is_some()))
        .count();
    let mut cvs: Vec<f64> = (0..n)
        .filter_map(|r| {
            let a: Vec<f64> = qc.iter().filter_map(|&k| measured(t, r, k)).collect();
            cv_percent(&a)
        })
        .collect();
    cvs.sort_by(f64::total_cmp);
    let cv = (!cvs.is_empty()).then(|| {
        let m = cvs.len() / 2;
        if cvs.len() % 2 == 1 {
            cvs[m]
        } else {
            (cvs[m - 1] + cvs[m]) / 2.0
        }
    });
    Parts {
        rows: n,
        shape: share(good),
        iso: share(iso),
        blank: (!blank.is_empty()).then(|| share(in_blank)),
        cv,
    }
}

/// The score: the weighted sum of the components in 0..1 (rows over the most rows of any trial; the QC CV over 100 %, at most 1), the blank share and the
/// CV taking away. A component that does not exist (no blank, no QC pair) counts 0 and is printed as `null`.
pub(crate) fn score(p: &Parts, rows_rel: f64, w: &Weights) -> f64 {
    w.rows * rows_rel + w.shape * p.shape + w.iso * p.iso
        - w.blank * p.blank.unwrap_or(0.0)
        - w.cv * p.cv.map_or(0.0, |c| (c / 100.0).min(1.0))
}
