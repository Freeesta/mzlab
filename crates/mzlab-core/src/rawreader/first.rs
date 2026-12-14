//! The first window on a Thermo `.raw` from one reading of its head: the provisional TIC (`early_tic`) and one scan as `early_scan::bytes` gives it,
//! with the container opened from the head already read (`RawFileReader::from_head`) and the trailer of that one scan read, no other. The reader
//! behind the index reads the trailer of every scan first: on the site that is most of a second per 40,000 scans before the first spectrum.
//! Anything this path cannot say exactly as the reader would (a damaged or non-finite scan, levels from the transition table) gives `None`, and the
//! caller goes on with the reader as before.

use opentfraw::RawFileReader;

use crate::early_scan;
use crate::readers::FileSet;

use super::stream::Stream;
use super::MAGIC;

/// What [`first`] read: the provisional TIC (`rt`, `tic`) and the bytes of `early_scan/1` of the scan asked, or `None` when only the TIC could be said.
pub struct First {
    pub rt: Vec<f64>,
    pub tic: Vec<f64>,
    pub scan: Option<Vec<u8>>,
}

/// Which scan [`first`] reads: number `k` of the index, the one of the provisional TIC nearest to a time (minutes), or the one at the apex of the
/// TIC (its first highest point, the scan the page shows first).
#[derive(Clone, Copy)]
pub enum Which {
    K(usize),
    Rt(f64),
    Apex,
}

/// The TIC and one scan of the `.raw` of `fs` (sample 0 of a dataset whose reader opens without centroiding); `None` when `fs` holds no `.raw` or its
/// head cannot say the TIC. `on_tic` hears the TIC as soon as it is read, before the scan (the page draws it meanwhile). The member is read and
/// given back to `fs`.
pub fn first(
    fs: &mut FileSet,
    which: Which,
    on_tic: &mut dyn FnMut(&[f64], &[f64]),
) -> Option<First> {
    let i = fs.find(".raw")?;
    if fs.testa(i, MAGIC.len()) != MAGIC {
        return None;
    }
    let m = fs.members.get_mut(i)?;
    let mut src = Stream::new(
        std::mem::replace(&mut m.data, Box::new(Vec::<u8>::new())),
        m.dim,
    );
    let got = read(&mut src, which, on_tic);
    m.data = src.inner;
    got
}

fn read(src: &mut Stream, which: Which, on_tic: &mut dyn FnMut(&[f64], &[f64])) -> Option<First> {
    let head = RawFileReader::scan_head(&mut *src).ok()?;
    let (rt, tic) = super::early::from_head(&head)?;
    on_tic(&rt, &tic);
    let (rows, finite) = rows(&head);
    let scan = pick(which, &rt, &tic, &rows)
        .filter(|_| finite)
        .and_then(|k| {
            let raw = opened(head, src, rows.len())?;
            scan(&raw, src, rows.len(), k)
        });
    Some(First { rt, tic, scan })
}

/// The rows of the index as far as the head says them (time and level: `from_head` has checked that the levels are the index's), and whether every
/// time and TIC is a number: one that is not makes the reader refuse the index (`readers_finite`), so that file goes the reader's way.
fn rows(head: &opentfraw::ScanHead) -> (Vec<(f64, u8)>, bool) {
    let rows = head
        .scans()
        .iter()
        .enumerate()
        .map(|(k, e)| {
            let l = head.level(k, false);
            (
                e.start_time,
                l.map_or(0, |l| u8::try_from(l).unwrap_or(u8::MAX)),
            )
        })
        .collect();
    let finite = head
        .scans()
        .iter()
        .all(|e| e.start_time.is_finite() && e.total_current.is_finite());
    (rows, finite)
}

/// The number of the scan `which` names.
fn pick(which: Which, rt: &[f64], tic: &[f64], rows: &[(f64, u8)]) -> Option<usize> {
    match which {
        Which::K(k) => Some(k),
        Which::Rt(t) => early_scan::nearest_rows(rows, t),
        Which::Apex => apex(rt, tic).and_then(|t| early_scan::nearest_rows(rows, t)),
    }
}

/// A `.raw` kept open after its head is read: the container opened once from that head, so each scan asked later reads its own trailer and points
/// and nothing else (the clicks on the provisional TIC of the site while the index is built). Each answer is the one [`first`] gives for the same
/// [`Which`], byte for byte.
pub struct Warm {
    src: Stream,
    raw: RawFileReader,
    rows: Vec<(f64, u8)>,
    rt: Vec<f64>,
    tic: Vec<f64>,
}

impl Warm {
    /// Opens the `.raw` of `fs` (it keeps that member); `None` when [`first`] would give no scan of it (no `.raw`, a head that cannot say the TIC,
    /// a time or TIC that is not a number, a container that does not open from the head). `on_tic` hears the TIC of [`first`] as soon as it is read.
    pub fn open(mut fs: FileSet, on_tic: &mut dyn FnMut(&[f64], &[f64])) -> Option<Warm> {
        let i = fs.find(".raw")?;
        if fs.testa(i, MAGIC.len()) != MAGIC {
            return None;
        }
        let m = fs.members.swap_remove(i);
        let mut src = Stream::new(m.data, m.dim);
        let head = RawFileReader::scan_head(&mut src).ok()?;
        let (rt, tic) = super::early::from_head(&head)?;
        on_tic(&rt, &tic);
        let (rows, finite) = rows(&head);
        let raw = opened(head, &mut src, rows.len()).filter(|_| finite)?;
        Some(Warm {
            src,
            raw,
            rows,
            rt,
            tic,
        })
    }

    /// The bytes of `early_scan/1` of the scan `which` names; `None` when that scan is left to the reader (past the index, damaged).
    pub fn scan(&mut self, which: Which) -> Option<Vec<u8>> {
        let k = pick(which, &self.rt, &self.tic, &self.rows)?;
        scan(&self.raw, &mut self.src, self.rows.len(), k)
    }
}

/// The time of the first highest point of the TIC (`apex` of tic-provvisorio.js).
pub fn apex(rt: &[f64], tic: &[f64]) -> Option<f64> {
    let mut b = 0;
    for i in 1..tic.len() {
        if tic[i] > tic[b] {
            b = i;
        }
    }
    rt.get(b).copied()
}

/// The container opened from the head already read, when it has the scans of the head.
fn opened(head: opentfraw::ScanHead, src: &mut Stream, n: usize) -> Option<RawFileReader> {
    let raw = RawFileReader::from_head(head, &mut *src).ok()?;
    (raw.num_scans as usize == n).then_some(raw)
}

/// Scan `k` as `early_scan::bytes` of the reader gives it: its row (`entry` of its metadata, the trailer of this scan alone) and its points.
fn scan(raw: &RawFileReader, src: &mut Stream, n: usize, k: usize) -> Option<Vec<u8>> {
    let idx = u32::try_from(k).ok()?;
    if k >= n {
        return None;
    }
    let meta = opentfraw::mzml::scan_metadata(raw, &mut *src, idx)?;
    let row = super::entry(raw, &meta);
    let (s, bad) = crate::raw::scan_or_row(raw, &mut *src, idx, false)?;
    let s = crate::mzidx_reader::cut(s).ok()?;
    let finite = row.rt.is_finite()
        && row.tic.is_finite()
        && s.mz.iter().all(|v| v.is_finite())
        && (0..s.mz.len()).all(|i| s.intensity_f64(i).is_finite());
    (!bad && finite).then(|| early_scan::bytes_of(&row, k, n, &s))
}
