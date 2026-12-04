//! `raw ms2 spectrum` and `raw ms2 xic` (`rawms2`): the precursor asked is matched to one group of product-ion scans, and only those scans are read.
//! The spectrum is the mean per bin over the group's scans (nothing subtracted), each bin with its loss from the precursor named from `rawloss`; its
//! `sum_evidence` is the evidence of `spectrum get --sum` (`specsum`) for the same window and precursor. The XIC is the trace of each product inside the
//! group's scans, judged by the `raw xic` judge, with its correlation to the MS1 trace of the precursor.

use std::collections::{BTreeMap, BTreeSet};

use crate::error::{Error, Result};
use crate::idxread::ReadAt;
use crate::json::{round, Out};
use crate::rawms2::{ce_of, members_head, Ask, Group, Groups, CE_TOL, LEVEL};
use crate::rawscan::ScanOut;
use crate::routes::Routes;

/// The group of `p`: the one whose median is nearest, within the tolerance at `p`; else `err.raw.ms2.precursor` naming the nearest three.
fn pick(g: &Groups, p: f64) -> Result<&Group> {
    let mut by: Vec<&Group> = g.v.iter().collect();
    crate::sortc::slice_by(&mut by, |a, b| {
        (a.mz - p)
            .abs()
            .total_cmp(&(b.mz - p).abs())
            .then(a.mz.total_cmp(&b.mz))
    });
    match by.first() {
        Some(b) if (b.mz - p).abs() <= g.tol.tol.at(p) => Ok(b),
        _ => {
            let near: Vec<String> = by
                .iter()
                .take(3)
                .map(|x| round(x.mz, 4).to_string())
                .collect();
            Err(Error::new("err.raw.ms2.precursor")
                .with("precursor", p)
                .with(
                    "nearest",
                    if near.is_empty() {
                        "none".into()
                    } else {
                        near.join(", ")
                    },
                ))
        }
    }
}

/// The `precursor` asked and the `match` found: the group's m/z, its spread, the distance and the channel-free count of its scans.
fn match_json(o: &mut Out, p: f64, grp: &Group) {
    o.raw(",\"precursor\":").num(p);
    o.raw(",\"match\":{\"precursor_mz\":")
        .num(round(grp.mz, 4))
        .raw(",\"precursor_min\":")
        .num(round(grp.lo, 4))
        .raw(",\"precursor_max\":")
        .num(round(grp.hi, 4));
    o.raw(",\"delta\":")
        .num(round(grp.mz - p, 4))
        .raw(",\"n_scans\":")
        .int(grp.pos.len() as i64)
        .raw("}");
}

/// Pearson's r of two equal-length series; `None` under 3 points or for a flat series.
fn pearson(x: &[f64], y: &[f64]) -> Option<f64> {
    let n = x.len() as f64;
    if x.len() < 3 {
        return None;
    }
    let (mx, my) = (x.iter().sum::<f64>() / n, y.iter().sum::<f64>() / n);
    let (mut sxy, mut sxx, mut syy) = (0.0, 0.0, 0.0);
    for (a, b) in x.iter().zip(y) {
        sxy += (a - mx) * (b - my);
        sxx += (a - mx) * (a - mx);
        syy += (b - my) * (b - my);
    }
    (sxx > 0.0 && syy > 0.0).then(|| sxy / (sxx * syy).sqrt())
}

/// `y` of the trace (`t`, `y`) at `at` by straight lines, `None` outside its first and last point.
fn interp(t: &[f64], y: &[f64], at: f64) -> Option<f64> {
    let k = t.partition_point(|&x| x < at);
    if k < t.len() && t[k] == at {
        return Some(y[k]);
    }
    if k == 0 || k >= t.len() {
        return None;
    }
    let f = (at - t[k - 1]) / (t[k] - t[k - 1]);
    Some(y[k - 1] + f * (y[k] - y[k - 1]))
}

impl<R: ReadAt> Routes<R> {
    /// The ion quantum of the product-ion level (`raw info`'s rule) with its JSON.
    fn ms2_quantum(&mut self) -> Result<(Option<f64>, String)> {
        let probe = self.probe(LEVEL, crate::rawxic::PROBE)?;
        let q = crate::rawinfo::quantum_of(Some(&probe))
            .filter(|q| q.accepted)
            .map(|q| q.q);
        Ok((q, crate::rawinfo::quantum_json(Some(&probe))))
    }

    pub(crate) fn ms2_spectrum(&mut self, ask: &Ask) -> Result<ScanOut> {
        let p = ask.precursor.unwrap_or(f64::NAN);
        let g = self.ms2_groups(ask, None)?;
        let grp = pick(&g, p)?;
        let (q, qjson) = self.ms2_quantum()?;
        let si = g.si.unwrap_or(0);
        let (lo, hi) = ask.rt.unwrap_or((f64::NEG_INFINITY, f64::INFINITY));
        let pos: Vec<usize> = {
            let (ar, scans) = self.idx.arrays_scans(si)?;
            grp.pos
                .iter()
                .copied()
                .filter(|&j| ar.rt[j] >= lo && ar.rt[j] <= hi)
                .filter(|&j| {
                    ask.ce.is_none_or(|e| {
                        scans
                            .get(ar.scan_ids[j] as usize)
                            .and_then(ce_of)
                            .is_some_and(|c| (c - e).abs() <= CE_TOL)
                    })
                })
                .collect()
        };
        let mut lut = vec![u32::MAX; self.idx.arrays(si)?.rt.len()];
        for (n, &j) in pos.iter().enumerate() {
            lut[j] = n as u32;
        }
        let mut sums: BTreeMap<i64, f64> = BTreeMap::new();
        let mut seen: BTreeSet<(i64, usize)> = BTreeSet::new();
        if !pos.is_empty() {
            self.idx.each_peak_for(si, &lut, |c, mz, y| {
                let k = ask.bin.of(mz);
                *sums.entry(k).or_default() += y;
                seen.insert((k, c));
            })?;
        }
        let n = pos.len() as f64;
        let mut present: BTreeMap<i64, usize> = BTreeMap::new();
        for (k, _) in &seen {
            *present.entry(*k).or_default() += 1;
        }
        let mut cells: Vec<(i64, f64)> = sums.into_iter().filter(|c| c.1 > 0.0).collect();
        crate::sortc::slice_by(&mut cells, |a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        let base = cells.first().map(|c| (c.0, c.1 / n));
        let keep = if ask.top == 0 {
            cells.len()
        } else {
            ask.top.min(cells.len())
        };
        let pc = ask.bin.centre(ask.bin.of(grp.mz));
        let nd = if ask.bin == crate::rawscan::Bin::Tenth {
            1
        } else {
            0
        };
        let mut losses: Vec<(i64, &str)> = Vec::new();
        let rows: Vec<String> = cells[..keep]
            .iter()
            .map(|&(k, s)| {
                let mz = ask.bin.centre(k);
                let loss = round(pc - mz, nd);
                let name = (loss > 0.0)
                    .then(|| crate::rawloss::name_of(loss, 0.3))
                    .flatten();
                if let Some(nm) = name {
                    if !losses.iter().any(|l| l.1 == nm) {
                        losses.push((loss.round() as i64, nm));
                    }
                }
                let mut o = Out::default();
                o.raw("{\"bin\":").int(k).raw(",\"mz\":").num(mz);
                o.raw(",\"mean\":").num(round(s / n, 3));
                o.raw(",\"share\":")
                    .num(round(100.0 * s / n / base.map_or(1.0, |b| b.1), 2));
                o.raw(",\"loss_da\":").num(loss).raw(",\"loss_name\":");
                match name {
                    Some(nm) => o.str(nm),
                    None => o.raw("null"),
                };
                o.raw(",\"n_scans_present\":")
                    .int(present.get(&k).copied().unwrap_or(0) as i64);
                o.raw(",\"counts\":")
                    .opt(q.map(|q| round(s / q, 3)))
                    .raw("}");
                o.0
            })
            .collect();
        crate::sortc::slice_by(&mut losses, |a, b| a.0.cmp(&b.0));
        let mut m = Out::default();
        m.raw(&members_head(ask, &g));
        match_json(&mut m, p, grp);
        m.raw(",\"bin\":")
            .str(ask.bin.name())
            .raw(",\"ce\":")
            .opt(ask.ce);
        m.raw(",\"top\":").int(ask.top as i64);
        m.raw(",\"ion_quantum\":").raw(&qjson);
        let ev = self.sum_evidence(
            LEVEL,
            (lo, hi),
            Some(grp.mz),
            None,
            crate::specsum::NO_BACKGROUND,
        )?;
        m.raw(",\"sum_evidence\":").raw(&ev);
        let mut s = Out::default();
        s.raw("{\"n_scans\":")
            .int(pos.len() as i64)
            .raw(",\"base_peak\":");
        match base {
            Some((k, v)) => s
                .raw("{\"mz\":")
                .num(ask.bin.centre(k))
                .raw(",\"mean\":")
                .num(round(v, 3))
                .raw("}"),
            None => s.raw("null"),
        };
        s.raw(",\"losses_found\":[");
        for (i, l) in losses.iter().enumerate() {
            s.raw(if i > 0 { "," } else { "" }).str(l.1);
        }
        s.raw("],\"n_bins\":").int(cells.len() as i64).raw("}");
        Ok(ScanOut {
            members: m.0,
            summary: s.0,
            n_bins: cells.len(),
            rows,
        })
    }

    /// The summed intensity within `win` Da of each mass of `mzs`, per scan of `pos` (positions of section `si`, in rt order).
    fn traces(&mut self, si: usize, pos: &[usize], mzs: &[f64], win: f64) -> Result<Vec<Vec<f64>>> {
        let mut lut = vec![u32::MAX; self.idx.arrays(si)?.rt.len()];
        for (n, &j) in pos.iter().enumerate() {
            lut[j] = n as u32;
        }
        let mut y = vec![vec![0.0; pos.len()]; mzs.len()];
        if !pos.is_empty() {
            self.idx.each_peak_for(si, &lut, |c, mz, v| {
                for (k, m) in mzs.iter().enumerate() {
                    if (mz - m).abs() <= win {
                        y[k][c] += v;
                    }
                }
            })?;
        }
        Ok(y)
    }

    pub(crate) fn ms2_xic(&mut self, ask: &Ask) -> Result<ScanOut> {
        let x = ask
            .xic
            .as_ref()
            .ok_or_else(|| crate::rawms2::bad("product", ""))?;
        let p = ask.precursor.unwrap_or(f64::NAN);
        let g = self.ms2_groups(ask, None)?;
        let grp = pick(&g, p)?;
        let (q, qjson) = self.ms2_quantum()?;
        let si = g.si.unwrap_or(0);
        let rt: Vec<f64> = {
            let ar = self.idx.arrays(si)?;
            grp.pos.iter().map(|&j| round(ar.rt[j], 4)).collect()
        };
        let ys = self.traces(si, &grp.pos, &x.mz, x.da)?;
        // the MS1 trace of the precursor over the window, for the correlation
        let (a, b) = x.rt;
        let ms1 = match self.idx.section_of(1, self.pol) {
            Some(s1) => {
                let (t1, pos1): (Vec<f64>, Vec<usize>) = {
                    let ar = self.idx.arrays(s1)?;
                    ar.rt
                        .iter()
                        .enumerate()
                        .filter(|&(_, &t)| t >= a && t <= b)
                        .map(|(j, &t)| (round(t, 4), j))
                        .unzip()
                };
                let y1 = self.traces(s1, &pos1, &[grp.mz], x.da)?.remove(0);
                Some((t1, y1))
            }
            None => None,
        };
        let dt_s = crate::rawxic_judge::step_seconds(&rt);
        let mut rows = Vec::with_capacity(x.mz.len());
        let (mut peaks, mut traces) = (0, 0);
        for (k, &m) in x.mz.iter().enumerate() {
            let y: Vec<f64> = ys[k].iter().map(|&v| round(v, 1)).collect();
            let j = crate::rawxic::judge(&rt, &y, x.rt, q, &x.t);
            peaks += usize::from(j.verdict == "peak");
            traces += usize::from(j.verdict == "trace");
            let mut row =
                crate::rawxic_json::row_json(m, x.da, x.rt, &j, (dt_s, q), false, &x.t.gates);
            let (mut u, mut v) = (Vec::new(), Vec::new());
            if let Some((t1, y1)) = &ms1 {
                for (i, &t) in rt.iter().enumerate().filter(|&(_, &t)| t >= a && t <= b) {
                    if let Some(w) = interp(t1, y1, t) {
                        u.push(y[i]);
                        v.push(w);
                    }
                }
            }
            row.pop();
            let mut o = Out::default();
            o.raw(",\"r_to_precursor\":")
                .opt(pearson(&u, &v).map(|r| round(r, 3)))
                .raw(",\"r_points\":")
                .int(u.len() as i64)
                .raw("}");
            rows.push(row + &o.0);
        }
        let n_win = rt.iter().filter(|&&t| t >= a && t <= b).count();
        let mut m = Out::default();
        m.raw(&members_head(ask, &g));
        match_json(&mut m, p, grp);
        m.raw(",\"da\":")
            .num(x.da)
            .raw(",\"ion_quantum\":")
            .raw(&qjson);
        let t = &x.t;
        m.raw(",\"thresholds\":{\"min_sn\":")
            .num(t.min_sn)
            .raw(",\"min_points\":")
            .int(t.min_points as i64)
            .raw(",\"alpha\":")
            .num(t.alpha)
            .raw(",\"side_min\":")
            .num(t.side_min)
            .raw(",\"gap_min\":")
            .num(t.gap_min)
            .raw("}");
        let mut s = Out::default();
        s.raw("{\"n_scans\":")
            .int(n_win as i64)
            .raw(",\"n_ms1_scans\":");
        match &ms1 {
            Some((t1, _)) => s.int(t1.len() as i64),
            None => s.raw("null"),
        };
        s.raw(",\"n_products\":")
            .int(x.mz.len() as i64)
            .raw(",\"products_with_peak\":")
            .int(peaks as i64)
            .raw(",\"products_with_trace\":")
            .int(traces as i64)
            .raw("}");
        Ok(ScanOut {
            members: m.0,
            summary: s.0,
            n_bins: rows.len(),
            rows,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{interp, pearson};

    #[test]
    fn pearson_and_interp_on_hand_numbers() {
        assert_eq!(
            pearson(&[1.0, 2.0, 3.0], &[2.0, 4.0, 6.0]).map(|r| (r * 1e9).round()),
            Some(1e9)
        );
        assert_eq!(pearson(&[1.0, 2.0], &[1.0, 2.0]), None);
        assert_eq!(pearson(&[1.0, 1.0, 1.0], &[1.0, 2.0, 3.0]), None);
        assert_eq!(interp(&[0.0, 1.0], &[0.0, 10.0], 0.25), Some(2.5));
        assert_eq!(interp(&[0.0, 1.0], &[0.0, 10.0], 1.0), Some(10.0));
        assert_eq!(interp(&[0.0, 1.0], &[0.0, 10.0], 1.5), None);
    }
}
