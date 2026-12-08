//! Normalisation by several internal standards: each row takes the factor of the standard nearest to it in RT (the first listed on a tie). Every
//! standard scales the files as `Method::Istd` does (target = median of its areas over the files that decide), so the scale stays near the raw
//! areas. A file with no peak of a standard gets NaN for the rows that standard serves: its cells are unavailable, never scaled by 1.

use mzlab_core::error::{Error, Result};

use crate::aligned::Aligned;
use crate::norm::{self, Method, Reference};
use crate::samples::Sample;

#[derive(Debug, Clone, PartialEq)]
pub struct Nearest {
    /// Row of each standard, in the order listed.
    pub std_rows: Vec<usize>,
    /// Per standard, one factor per file (NaN where the file has no peak of it).
    pub per_std: Vec<Vec<f64>>,
    /// Per row of the table, the index in `std_rows` of the standard it uses.
    pub std_of: Vec<u32>,
}

impl Nearest {
    pub fn build(t: &Aligned, samples: &[Sample], refs: &[Reference]) -> Result<Nearest> {
        let std_rows = refs
            .iter()
            .map(|r| norm::standard(t, r))
            .collect::<Result<Vec<_>>>()?;
        if std_rows.is_empty() || (1..std_rows.len()).any(|i| std_rows[..i].contains(&std_rows[i]))
        {
            return Err(norm::bad());
        }
        let per_std = refs
            .iter()
            .map(|r| norm::factors(t, samples, &Method::Istd(r.clone())))
            .collect::<Result<Vec<_>>>()?;
        let std_of = (0..t.len())
            .map(|r| {
                let d = |i: &usize| (t.rt[r] - t.rt[std_rows[*i]]).abs();
                (0..std_rows.len())
                    .min_by(|a, b| d(a).total_cmp(&d(b)))
                    .unwrap_or(0) as u32
            })
            .collect();
        Ok(Nearest {
            std_rows,
            per_std,
            std_of,
        })
    }

    /// The factor of the cell: the one of the standard that serves the row.
    pub fn factor(&self, row: usize, file: usize) -> f64 {
        self.per_std[self.std_of[row] as usize][file]
    }

    /// A summary per file for the report: the median of its factors over the standards, NaN when no standard has a peak there.
    pub fn per_file(&self) -> Vec<f64> {
        (0..self.per_std[0].len())
            .map(|k| {
                let mut v: Vec<f64> = self
                    .per_std
                    .iter()
                    .map(|f| f[k])
                    .filter(|x| x.is_finite())
                    .collect();
                mzlab_core::signal::median_or_in(&mut v, f64::NAN)
            })
            .collect()
    }

    /// Per standard: its row id, the rows it serves and the files without a peak of it.
    pub fn evidence_json(&self, t: &Aligned, samples: &[Sample]) -> String {
        let mut j = mzlab_core::json::Out::default();
        j.raw("{\"standards\":[");
        for (s, &row) in self.std_rows.iter().enumerate() {
            let served = self.std_of.iter().filter(|&&x| x as usize == s).count();
            j.raw(if s > 0 { ",{\"id\":" } else { "{\"id\":" })
                .int(i64::from(t.id(row)))
                .raw(",\"rt\":")
                .num(t.rt[row])
                .raw(",\"rows\":")
                .int(served as i64);
            j.raw(",\"missing\":[");
            let missing = (0..t.n_files).filter(|&k| !self.per_std[s][k].is_finite());
            for (n, k) in missing.enumerate() {
                j.raw(if n > 0 { "," } else { "" }).str(&samples[k].file);
            }
            j.raw("]}");
        }
        j.raw("]}");
        j.0
    }
}

pub(crate) fn per_row_blank_error() -> Error {
    Error::new("error.normPerRow")
}
