//! `raw ms2 find` (`rawms2`, `docs/agenti/raw-ms2.md`): which product-ion scans hold a given fragment (a peak within the tolerance) or a given neutral
//! loss (precursor minus peak), each peak at least `min_rel` % of its scan's base peak. Several targets are all required in the same scan. The text
//! form (`frag 91.0542 65.0386`, `nl 43.9898`, `loss CO2`, `fragment C7H7+`) is read here, so the site, the app and the CLI read one grammar.

use crate::error::Result;
use crate::json::{round, Out};
use crate::rawms2::{bad, members_head, tol_used, Ask, Groups, LEVEL};
use crate::rawscan::ScanOut;
use crate::routes::{Query, Routes};

/// Smallest share of the scan's base peak a fragment must reach (%), and the rows the route returns when `limit` is not given.
pub const MIN_REL: f64 = 5.0;
pub const LIMIT: usize = 200;

/// The targets of the question: fragment m/z values and neutral losses (Da), the share asked and the rows kept.
#[derive(Clone, Debug, PartialEq)]
pub struct Find {
    pub frag: Vec<f64>,
    pub loss: Vec<f64>,
    pub min_rel: f64,
    pub limit: usize,
}

/// A comma list: each item is a number or, for a fragment, an ion formula with its charge and, for a loss, a neutral formula.
fn list(k: &str, v: &str, one: fn(&str) -> Result<f64>) -> Result<Vec<f64>> {
    v.split(',')
        .map(|t| {
            let t = t.trim();
            if t.is_empty() {
                Err(bad(k, v))
            } else {
                one(t)
            }
        })
        .collect()
}

/// A fragment word of the text form: a number or an ion formula with its charge (`C7H7+`).
fn frag_of(t: &str) -> Result<f64> {
    match t.replace(',', ".").parse::<f64>() {
        Ok(x) if x.is_finite() && x > 0.0 => Ok(x),
        Ok(_) => Err(bad("frag", t)),
        Err(_) => crate::elements::ion_text_mz(t)
            .map(|x| x.0)
            .map_err(|_| bad("frag", t)),
    }
}

/// A loss word of the text form: a number (Da) or a neutral formula (`CO2`).
fn loss_of(t: &str) -> Result<f64> {
    match t.replace(',', ".").parse::<f64>() {
        Ok(x) if x.is_finite() && x > 0.0 => Ok(x),
        Ok(_) => Err(bad("loss", t)),
        Err(_) => {
            let f = crate::elements::parse_formula(t).map_err(|_| bad("loss", t))?;
            let m = crate::elements::mass(&f);
            if m > 0.0 {
                Ok(m)
            } else {
                Err(bad("loss", t))
            }
        }
    }
}

/// `frag 91.0542 65.0386 nl CO2`: the words after `frag`/`fragment`/`product` are fragments, after `nl`/`loss` neutral losses; a text with no keyword is refused.
pub fn read_text(text: &str) -> Result<(Vec<f64>, Vec<f64>)> {
    let (mut frag, mut loss) = (Vec::new(), Vec::new());
    let mut mode = 0u8;
    for w in text
        .split(|c: char| c.is_whitespace() || c == ';')
        .filter(|w| !w.is_empty())
    {
        match w.to_ascii_lowercase().as_str() {
            "frag" | "fragment" | "product" | "fragments" => mode = 1,
            "nl" | "loss" | "losses" => mode = 2,
            _ if mode == 1 => frag.push(frag_of(w)?),
            _ if mode == 2 => loss.push(loss_of(w)?),
            _ => return Err(bad("q", text)),
        }
    }
    if frag.is_empty() && loss.is_empty() {
        return Err(bad("q", text));
    }
    Ok((frag, loss))
}

impl Find {
    /// `frag=A,B` and/or `loss=X` (numbers or formulas: `C7H7+`, `CO2`), or the text `q=frag 91.05 nl CO2`; `min_rel=P` (0..100, default 5) and `limit=N` (default 200, 0 keeps every scan).
    pub fn of(q: &Query) -> Result<Find> {
        let (mut frag, mut loss) = (Vec::new(), Vec::new());
        if let Some(t) = q.some("q") {
            if q.some("frag").is_some() || q.some("loss").is_some() {
                return Err(bad("q", t));
            }
            (frag, loss) = read_text(t)?;
        }
        if let Some(v) = q.some("frag") {
            frag = list("frag", v, frag_of)?;
        }
        if let Some(v) = q.some("loss") {
            loss = list("loss", v, loss_of)?;
        }
        if frag.is_empty() && loss.is_empty() {
            return Err(bad("frag", ""));
        }
        let min_rel = match q.some("min_rel") {
            None => MIN_REL,
            Some(v) => v
                .trim()
                .parse::<f64>()
                .ok()
                .filter(|x| (0.0..=100.0).contains(x))
                .ok_or_else(|| bad("min_rel", v))?,
        };
        let limit = match q.some("limit") {
            None => LIMIT,
            Some(v) => v.trim().parse::<usize>().map_err(|_| bad("limit", v))?,
        };
        Ok(Find {
            frag,
            loss,
            min_rel,
            limit,
        })
    }

    /// The targets in the order they are printed: fragments, then losses.
    fn targets(&self) -> impl Iterator<Item = (bool, f64)> + '_ {
        self.frag
            .iter()
            .map(|&m| (false, m))
            .chain(self.loss.iter().map(|&m| (true, m)))
    }
}

/// The strongest peak of one scan near one target: its m/z and intensity.
#[derive(Clone, Copy)]
struct Best {
    mz: f64,
    y: f64,
}

/// One matching scan: where it is and the peak found for each target.
struct Hit {
    sid: i64,
    rt: f64,
    prec: f64,
    ce: Option<f64>,
    peaks: Vec<(f64, f64)>,
    rel_min: f64,
}

impl<R: crate::idxread::ReadAt> Routes<R> {
    /// `op=find`: the product-ion scans of the sample (inside `rt`) that hold every fragment and loss asked.
    pub(crate) fn ms2_find(&mut self, ask: &Ask) -> Result<ScanOut> {
        let fd = ask.find.as_ref().ok_or_else(|| bad("frag", ""))?;
        let si = self.idx.section_of(LEVEL, self.pol);
        let mut g = Groups {
            si,
            n_level: 0,
            n_no_precursor: 0,
            tol: tol_used(ask, None),
            v: Vec::new(),
        };
        let (mut hits, mut n_read) = (Vec::new(), 0);
        if let Some(si) = si {
            (hits, n_read) = self.find_hits(si, ask, fd, &mut g)?;
        }
        crate::sortc::slice_by(&mut hits, |a, b| {
            b.rel_min
                .total_cmp(&a.rel_min)
                .then(a.rt.total_cmp(&b.rt))
                .then(a.sid.cmp(&b.sid))
        });
        let n_match = hits.len();
        let keep = if fd.limit == 0 {
            n_match
        } else {
            fd.limit.min(n_match)
        };
        let targets: Vec<(bool, f64)> = fd.targets().collect();
        let rows: Vec<String> = hits[..keep].iter().map(|h| row(h, &targets)).collect();
        let mut m = Out::default();
        m.raw(&members_head(ask, &g));
        m.raw(",\"frag\":").floats(&fd.frag);
        m.raw(",\"loss\":").floats(&fd.loss);
        m.raw(",\"min_rel\":").num(fd.min_rel);
        let mut s = Out::default();
        s.raw("{\"n_scans\":")
            .int(n_read as i64)
            .raw(",\"n_matches\":")
            .int(n_match as i64)
            .raw(",\"n_shown\":")
            .int(keep as i64)
            .raw(",\"limit\":")
            .int(fd.limit as i64)
            .raw("}");
        Ok(ScanOut {
            members: m.0,
            summary: s.0,
            n_bins: rows.len(),
            rows,
        })
    }

    /// The scans of section `si` inside the window that hold every target, and how many were read; `g` gets the scan counts and the tolerance in force.
    fn find_hits(
        &mut self,
        si: usize,
        ask: &Ask,
        fd: &Find,
        g: &mut Groups,
    ) -> Result<(Vec<Hit>, usize)> {
        let (ar, scans) = self.idx.arrays_scans(si)?;
        g.n_level = ar.rt.len();
        let an = ar
            .scan_ids
            .iter()
            .filter_map(|&k| scans.get(k as usize)?.an.clone())
            .find(|a| !a.is_empty() && a != "?");
        g.tol = tol_used(ask, an);
        let tol = g.tol.tol;
        let mut lut = vec![u32::MAX; ar.rt.len()];
        let mut pos: Vec<usize> = Vec::new();
        let mut prec: Vec<f64> = Vec::new();
        for (j, &t) in ar.rt.iter().enumerate() {
            let p = scans
                .get(ar.scan_ids[j] as usize)
                .map_or(f64::NAN, |s| s.prec(f64::NAN));
            g.n_no_precursor += usize::from(!p.is_finite());
            if ask.rt.is_none_or(|(a, b)| t >= a && t <= b) {
                lut[j] = pos.len() as u32;
                pos.push(j);
                prec.push(p);
            }
        }
        let targets: Vec<(bool, f64)> = fd.targets().collect();
        let nt = targets.len();
        let mut best: Vec<Option<Best>> = vec![None; pos.len() * nt];
        let mut base = vec![0.0f64; pos.len()];
        if !pos.is_empty() {
            self.idx.each_peak_for(si, &lut, |c, mz, y| {
                base[c] = base[c].max(y);
                for (t, &(is_loss, v)) in targets.iter().enumerate() {
                    let want = if is_loss { prec[c] - v } else { v };
                    if want.is_finite() && (mz - want).abs() <= tol.at(want) {
                        let b = &mut best[c * nt + t];
                        if b.is_none_or(|o| y > o.y) {
                            *b = Some(Best { mz, y });
                        }
                    }
                }
            })?;
        }
        let (ar, scans) = self.idx.arrays_scans(si)?;
        let mut hits = Vec::new();
        for (c, &j) in pos.iter().enumerate() {
            let rel = |b: Best| 100.0 * b.y / base[c];
            let found: Option<Vec<Best>> = best[c * nt..(c + 1) * nt]
                .iter()
                .map(|b| b.filter(|b| base[c] > 0.0 && rel(*b) >= fd.min_rel))
                .collect();
            let Some(found) = found else { continue };
            hits.push(Hit {
                sid: ar.scan_ids[j],
                rt: ar.rt[j],
                prec: prec[c],
                ce: scans
                    .get(ar.scan_ids[j] as usize)
                    .and_then(crate::rawms2::ce_of),
                peaks: found.iter().map(|b| (b.mz, rel(*b))).collect(),
                rel_min: found.iter().map(|b| rel(*b)).fold(f64::INFINITY, f64::min),
            });
        }
        Ok((hits, pos.len()))
    }
}

/// One row: the scan, its precursor and, for each target, the peak found with its error and its share of the base peak.
fn row(h: &Hit, targets: &[(bool, f64)]) -> String {
    let mut o = Out::default();
    o.raw("{\"scan\":")
        .int(h.sid)
        .raw(",\"rt\":")
        .num(round(h.rt, 4));
    o.raw(",\"precursor_mz\":")
        .opt(h.prec.is_finite().then(|| round(h.prec, 4)))
        .raw(",\"ce\":")
        .opt(h.ce.map(|c| round(c, 2)));
    o.raw(",\"rel_min\":").num(round(h.rel_min, 2));
    o.raw(",\"hits\":[");
    for (i, (&(is_loss, v), &(mz, rel))) in targets.iter().zip(&h.peaks).enumerate() {
        let err = if is_loss { (h.prec - mz) - v } else { mz - v };
        o.raw(if i > 0 { "," } else { "" });
        o.raw("{\"kind\":")
            .str(if is_loss { "loss" } else { "frag" });
        o.raw(",\"target\":").num(v);
        o.raw(",\"mz\":").num(round(mz, 4));
        o.raw(",\"error_da\":").num(round(err, 5));
        o.raw(",\"error_ppm\":").num(round(err / mz * 1e6, 2));
        o.raw(",\"rel\":").num(round(rel, 2)).raw("}");
    }
    o.raw("]}");
    o.0
}

#[cfg(test)]
#[path = "rawms2_find_tests.rs"]
mod tests;
