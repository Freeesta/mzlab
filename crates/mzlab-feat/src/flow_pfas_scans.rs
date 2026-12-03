//! The MS2 scans `flow_pfas` looks at, from an mzML or from the `.mzidx` index the page keeps (the browser never holds the mzML): the same fields either way, so the evidence of a
//! scan does not depend on where it was read.

use crate::flow_src::{Data, Extra};
use crate::sortc::SortC;
use mzlab_core::error::Result;
use mzlab_core::idxread::Index;
use mzlab_core::mzml_estimate;

/// One MS2 scan: its position in the file, id, RT (min), selected ion, isolation window and centroids.
pub struct Ms2Scan {
    pub index: usize,
    pub id: String,
    pub rt: f64,
    pub prec: Option<f64>,
    pub iso: Option<(f64, f64)>,
    pub mz: Vec<f64>,
    pub y: Vec<f64>,
}

fn of_index(d: &mut Data) -> Result<Vec<Ms2Scan>> {
    let size = d.len() as u64;
    let mut ix = Index::open(d.at(), size)?;
    let mut out = Vec::new();
    for pol in [1i8, -1, 0] {
        let Some(si) = ix.section_of(2, Some(pol)) else {
            continue;
        };
        let ids = ix.arrays(si)?.scan_ids.clone();
        let mut peaks: Vec<(Vec<f64>, Vec<f64>)> = vec![Default::default(); ids.len()];
        ix.each_peak(si, 0, ix.sections[si].n_peaks, |p, mz, it| {
            if let Some(e) = peaks.get_mut(p) {
                e.0.push(mz);
                e.1.push(it);
            }
        })?;
        for (g, (mz, y)) in ids.iter().zip(peaks) {
            let Some(s) = (*g >= 0).then(|| ix.scans.get(*g as usize)).flatten() else {
                continue;
            };
            let prec = s.precursor.filter(|p| *p != 0.0);
            out.push(Ms2Scan {
                index: *g as usize,
                id: format!("scan={}", *g + 1),
                rt: s.rt,
                prec,
                iso: s.iso,
                mz,
                y,
            });
        }
    }
    out.sortc_by(|a, b| a.index.cmp(&b.index));
    Ok(out)
}

/// The MS2 scans of a file in scan order; a file whose decoding does not fit in `cap` bytes (`held` bytes of files are in memory, at least its own) is refused
/// with `error.memoryBudget` (phase `read`).
pub fn scans_of(d: &mut Data, held: usize, cap: usize) -> Result<Vec<Ms2Scan>> {
    if d.starts_with(b"MZIDX")? {
        mzml_estimate::check(held.max(d.len()) * 3, cap)?;
        return of_index(d);
    }
    let x = d.inputs()?;
    mzml_estimate::check(mzml_estimate::bytes(&x, held.max(d.len())), cap)?;
    let run = d.run()?;
    let extra = d.extras()?;
    let extra = if extra.len() == run.spectra.len() {
        extra
    } else {
        vec![Extra::default(); run.spectra.len()]
    };
    Ok(run
        .spectra
        .into_iter()
        .zip(extra)
        .filter(|(s, _)| s.level == 2)
        .map(|(s, e)| {
            let y = (0..s.mz.len()).map(|i| s.intensity_f64(i)).collect();
            let prec = s.precursor.filter(|p| *p != 0.0);
            Ms2Scan {
                index: s.index,
                id: s.id,
                rt: s.rt,
                prec,
                iso: e.iso,
                mz: s.mz,
                y,
            }
        })
        .collect())
}
