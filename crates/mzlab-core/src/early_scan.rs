//! One scan of a vendor file read straight from its reader, before the index of the file exists: the first window on a file (its TIC from
//! `readers::tic_ms1`, a spectrum at the click) does not wait for the index. The points are the ones the index gives for the same scan once it is
//! built (`mzidx_reader::spettro`, what `source::ReaderSource` reads), and the fields are those of the row of `Reader::index`.

use crate::json::Out;
use crate::readers::{Reader, ScanEntry};
use crate::Result;

/// The scan the first window shows for the time `rt` (minutes): the nearest of the scans of the provisional TIC (`readers::tic_ms1`: the MS1 scans, or
/// every scan of a file with none); the earlier one of two at the same distance. `None` for an empty index or a time that is not a number.
pub fn nearest(entries: &[ScanEntry], rt: f64) -> Option<usize> {
    if rt.is_nan() {
        return None;
    }
    let ms1 = entries.iter().any(|v| v.livello == 1);
    let mut best: Option<(usize, f64)> = None;
    for (k, v) in entries.iter().enumerate() {
        if ms1 && v.livello != 1 {
            continue;
        }
        // an infinite time picks the last scan (or the first): every distance to it would be the same
        let d = if rt.is_infinite() {
            -v.rt * rt.signum()
        } else {
            (v.rt - rt).abs()
        };
        if best.is_none_or(|(_, b)| d < b) {
            best = Some((k, d));
        }
    }
    best.map(|(k, _)| k)
}

/// Scan `k` of sample `c` as bytes: the length of a JSON head (u32, little endian), the head
/// `{"schema":"early_scan/1","k","scans","rt","level","polarity","profile","filter","id","n"}`, then `n` m/z and `n` intensities as little-endian doubles.
/// `err.scan.outside` for a `k` beyond the index.
pub fn bytes(l: &mut dyn Reader, c: usize, k: usize) -> Result<Vec<u8>> {
    let index = l.index(c)?;
    let scans = index.len();
    let Some(e) = index.get(k) else {
        return Err(crate::Error::new("err.scan.outside"));
    };
    let (rt, level, polarity, filter, id) =
        (e.rt, e.livello, e.polarita, e.filtro.clone(), e.id.clone());
    let s = crate::mzidx_reader::spettro(l, c, k)?;
    let n = s.mz.len();
    let mut o = Out::default();
    o.raw("{\"schema\":\"early_scan/1\",\"k\":").int(k as i64);
    o.raw(",\"scans\":")
        .int(scans as i64)
        .raw(",\"rt\":")
        .num(rt);
    o.raw(",\"level\":")
        .int(i64::from(level))
        .raw(",\"polarity\":")
        .int(i64::from(polarity));
    o.raw(",\"profile\":")
        .raw(if s.profile { "true" } else { "false" });
    o.raw(",\"filter\":").str(&filter).raw(",\"id\":").str(&id);
    o.raw(",\"n\":").int(n as i64).raw("}");
    let mut out = Vec::with_capacity(4 + o.0.len() + 16 * n);
    out.extend_from_slice(&(o.0.len() as u32).to_le_bytes());
    out.extend_from_slice(o.0.as_bytes());
    s.mz.iter()
        .for_each(|v| out.extend_from_slice(&v.to_le_bytes()));
    (0..n).for_each(|i| out.extend_from_slice(&s.intensity_f64(i).to_le_bytes()));
    Ok(out)
}
