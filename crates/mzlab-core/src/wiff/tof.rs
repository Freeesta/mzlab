//! The TDC blocks of the SCIEX TOF instruments (TripleTOF, ZenoTOF) in a `.wiff.scan`: decoded by `dad::decode_tof_block`, turned into m/z with the
//! calibration the sample keeps for each scan (`dad::TofSampleData`). A point is a bin with its ion count; nothing else is stored, so the scan is
//! sparse profile data. Checked against ProteoWizard's mzML in `tests/wiff_tof_reference.rs`.

use super::bad;
use super::dad::{decode_tof_block, tof_bin_step, TofSampleData};
use super::modes::is_tof;
use super::scan::{Block, Points};
use super::{Experiment, Record};
use crate::error::Result;
use crate::idxread::ReadAt;
use crate::ole::Ole;

/// What turns the ticks of a block into m/z: $m/z = ((\text{tick} \cdot dt - t_0) \cdot a)^2$, with `step` ticks per bin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tof {
    pub a: f64,
    pub t0: f64,
    pub dt: f64,
    pub step: u32,
}

impl Tof {
    fn mz(&self, tick: u32) -> f64 {
        let root = ((f64::from(tick) * self.dt - self.t0) * self.a).max(0.0);
        root * root
    }
}

/// Sets `Record::tof` of the scans of the TOF experiments (`codes` 8 and 9): the calibration of scan `cycle * n_exp + experiment`, the bin step of the experiment.
/// A scan with no calibration of its own keeps `None`, so it is counted as damaged and never read with a guess; a TOF sample with no calibration at all is refused.
pub(super) fn mark(
    ole: &Ole,
    sample: u32,
    experiments: &[Experiment],
    records: &mut [Record],
) -> Result<()> {
    let n_exp = experiments.len().max(1);
    if !experiments.iter().any(|e| e.code.is_some_and(is_tof)) {
        return Ok(());
    }
    let Some(data) = TofSampleData::read(ole, sample) else {
        return Err(bad("TOF scans without TDC calibration"));
    };
    let steps: Vec<Option<u32>> = (0..experiments.len())
        .map(|i| tof_bin_step(ole, sample, i))
        .collect();
    for r in records.iter_mut() {
        if !experiments
            .get(r.experiment)
            .and_then(|e| e.code)
            .is_some_and(is_tof)
        {
            continue;
        }
        let (Some(&Some(step)), Some(&(a, t0, _))) = (
            steps.get(r.experiment),
            data.scan_calibration.get(r.cycle * n_exp + r.experiment),
        ) else {
            continue;
        };
        // the calibration of a scan with data is finite; anything else is left unread (damaged), never a guess
        if !(a.is_finite() && t0.is_finite() && a > 0.0) {
            continue;
        }
        r.tof = Some(Tof {
            a,
            t0,
            dt: data.tdc_bin_time_ns,
            step,
        });
    }
    Ok(())
}

/// The block of `r` read as a TDC block: its points (`keep`) or only their number. A block that is not one is damaged, never a scan.
pub(super) fn read_block(
    scan: &mut dyn ReadAt,
    scan_len: u64,
    r: &Record,
    t: &Tof,
    keep: bool,
) -> Result<Block> {
    // a row with no block (a cycle with no ion) is an empty scan, left out like the other readers' empty scans
    if r.size == 0 {
        return Ok(Block::Counted { n: 0, version: 2 });
    }
    let Ok(len) = usize::try_from(r.data_end().min(scan_len).saturating_sub(r.at)) else {
        return Ok(Block::Damaged);
    };
    let mut bytes = vec![0u8; len];
    scan.read_at(r.at, &mut bytes)?;
    let Ok(points) = decode_tof_block(&bytes, t.step) else {
        return Ok(Block::Damaged);
    };
    if !keep {
        return Ok(Block::Counted {
            n: points.len(),
            version: 2,
        });
    }
    Ok(Block::Scan(Points {
        mz: points.iter().map(|&(tick, _)| t.mz(tick)).collect(),
        intensity: points.iter().map(|&(_, n)| f64::from(n)).collect(),
        version: 2,
    }))
}
