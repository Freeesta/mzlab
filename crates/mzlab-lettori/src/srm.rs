//! SRM/MRM stored as scans: a level-2 scan with an SRM (or CRM) filter whose points are the products of one precursor becomes, per transition, a chromatogram
//! with the id `SRM SIC Q1=<q1> Q3=<q3>` (`mzmlhead::srm_id` reads it), followed by ` ce=<eV>` when the collision energy is known and ` polarity=negative`
//! for the negative ones. The Q3 of a point is its m/z (the centre of the product window; ProteoWizard writes the same), the collision energy comes from the
//! `@cid25.0` of the filter or, when the filter has none (the TSQ filters never have), from the transition table of `method/1` (`ms…transitions`), which also
//! gives the polarity of the transition (a TSQ scan carries a fixed polarity).
use mzlab_core::error::Result;
use mzlab_core::mzml::{ChromKind, Chromatogram, Spectrum};
use mzlab_core::mzmlwrite::{Header, SpectrumExtra};
use mzlab_core::readers::{ChromatogramEntry, Field, Format, Losses, Reader, Sample, ScanEntry};

/// Products closer than this (m/z) to the Q3 of a transition belong to it.
pub const Q3_TOLERANCE: f64 = 0.005;
/// Precursors closer than this (m/z) to the Q1 of a transition belong to it.
pub const Q1_TOLERANCE: f64 = 0.005;
const UNITS: &str = "number of detector counts";

fn srm_filter(f: &str) -> bool {
    let f = f.to_ascii_lowercase();
    f.contains("srm") || f.contains("mrm") || f.contains("crm")
}

/// The collision energy of a filter: the number after `@cid` (or `@hcd`, …) of the first reaction.
fn ce_of_the_filter(f: &str) -> Option<f64> {
    let after = f.get(f.find('@')? + 1..)?;
    let n = after.trim_start_matches(|c: char| c.is_ascii_alphabetic());
    let fine = n
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(n.len());
    n.get(..fine)?.parse().ok().filter(|v: &f64| *v > 0.0)
}

/// A transition of the table of the method: `(q1, q3, collision energy, polarity)`.
type FromMethod = (f64, f64, Option<f64>, i8);

/// The number after `"key":` in `seg` (the document is written by `method.rs`, so keys are quoted and followed by a colon and, at most, one blank).
fn number_of(seg: &str, key: &str) -> Option<f64> {
    let k = seg.find(key)?;
    let rest = seg.get(k + key.len()..)?.trim_start();
    let end = rest
        .find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '-' | '+' | 'e' | 'E')))
        .unwrap_or(rest.len());
    rest.get(..end)?
        .parse()
        .ok()
        .filter(|v: &f64| v.is_finite())
}

/// The transitions of the `method/1` document `m` (`ms.periods[].experiments[].transitions[]`), read without a JSON parser (the module is size-capped): every
/// `"q1":` opens a transition that goes on to the next one. Nothing when `m` has none or cannot be read.
fn transitions_of_the_method(m: &str) -> Vec<FromMethod> {
    let Some(from) = m.find("\"transitions\"") else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut starts: Vec<usize> = m
        .match_indices("\"q1\":")
        .map(|(i, _)| i)
        .filter(|i| *i > from && m.get(i.saturating_sub(1)..*i) != Some("\\"))
        .collect();
    starts.push(m.len());
    for w in starts.windows(2) {
        let Some(seg) = m.get(w[0]..w[1]) else {
            continue;
        };
        let (Some(q1), Some(q3)) = (number_of(seg, "\"q1\":"), number_of(seg, "\"q3\":")) else {
            continue;
        };
        let pol = match seg.find("\"polarity\":").and_then(|k| seg.get(k + 11..)) {
            Some(r) if r.trim_start().starts_with("\"positive\"") => 1,
            Some(r) if r.trim_start().starts_with("\"negative\"") => -1,
            _ => 0,
        };
        out.push((q1, q3, number_of(seg, "\"ce_eV\":"), pol));
    }
    out
}

struct Transition {
    q1: f64,
    q3: f64,
    ce: Option<f64>,
    polarity: i8,
    time: Vec<f64>,
    intensity: Vec<f64>,
}

/// A reader that also gives the SRM traces of the scans of the reader it wraps (unless that one has SRM chromatograms of its own).
pub struct SrmFromScans {
    inner: Box<dyn Reader>,
    /// The traces of each sample asked for so far (a few at most: a list is enough).
    cache: Vec<(usize, Vec<Chromatogram>)>,
}

impl SrmFromScans {
    pub fn new(inner: Box<dyn Reader>) -> Self {
        SrmFromScans {
            inner,
            cache: Vec::new(),
        }
    }

    fn traces(&mut self, c: usize) -> Result<&Vec<Chromatogram>> {
        let i = match self.cache.iter().position(|(k, _)| *k == c) {
            Some(i) => i,
            None => {
                let t = self.build(c)?;
                self.cache.push((c, t));
                self.cache.len() - 1
            }
        };
        Ok(&self.cache[i].1)
    }

    fn build(&mut self, c: usize) -> Result<Vec<Chromatogram>> {
        if self
            .inner
            .chromatograms(c)?
            .iter()
            .any(|v| v.tipo == ChromKind::Srm)
        {
            return Ok(Vec::new());
        }
        // only what the transitions need of the SRM rows (no strings cloned, nothing at all when no scan is SRM)
        let rows: Vec<SrmRow> = self
            .inner
            .index_without_tic(c)?
            .iter()
            .enumerate()
            .filter(|(_, r)| scan_srm(r))
            .map(|(k, r)| SrmRow {
                k,
                q1: r.precursore.unwrap_or(0.0),
                rt: r.rt,
                polarity: r.polarita,
                ce: ce_of_the_filter(&r.filtro),
            })
            .collect();
        let mut tr = transitions_from_the_scans(&mut *self.inner, c, &rows)?;
        if tr.iter().any(|t| t.ce.is_none())
            && let Ok(m) = self.inner.method(c)
        {
            complete_from_method(&m, &mut tr);
        }
        Ok(tr.into_iter().enumerate().map(chromatogram_of).collect())
    }
}

/// The SRM row of the index that the transitions are made of.
struct SrmRow {
    k: usize,
    q1: f64,
    rt: f64,
    polarity: i8,
    ce: Option<f64>,
}

/// A tolerance-wide cell of m/z: two values within the tolerance fall in the same or in neighbouring cells.
fn cell(x: f64, tolerance: f64) -> i64 {
    (x / tolerance).floor() as i64
}

type Key = (i8, Option<u64>, i64, i64);

/// One transition for every distinct (Q1, Q3, polarity, collision energy) of the SRM scans of `rows`. The transition a point belongs to is the first made
/// that matches within the tolerances, found through the cells of (Q1, Q3) of the transitions (the same answer as a walk of the list, without the walk).
fn transitions_from_the_scans(
    inner: &mut dyn Reader,
    c: usize,
    rows: &[SrmRow],
) -> Result<Vec<Transition>> {
    let mut tr: Vec<Transition> = Vec::new();
    // (cell, transition) pairs kept sorted by cell: a binary search instead of a hash map keeps the `.wasm` small
    let mut cells: Vec<(Key, usize)> = Vec::new();
    for r in rows {
        let s = inner.scan(c, r.k)?;
        let ce_bits = r.ce.map(f64::to_bits);
        for (i, &q3) in s.mz.iter().enumerate() {
            let y = s.intensity_f64(i);
            let (c1, c3) = (cell(r.q1, Q1_TOLERANCE), cell(q3, Q3_TOLERANCE));
            let found = (c1 - 1..=c1 + 1)
                .flat_map(|a| (c3 - 1..=c3 + 1).map(move |b| (r.polarity, ce_bits, a, b)))
                .flat_map(|key| {
                    let at = cells.partition_point(|e| e.0 < key);
                    cells[at..].iter().take_while(move |e| e.0 == key)
                })
                .map(|e| e.1)
                .filter(|&j| {
                    let t = &tr[j];
                    (t.q1 - r.q1).abs() <= Q1_TOLERANCE && (t.q3 - q3).abs() <= Q3_TOLERANCE
                })
                .min();
            let j = match found {
                Some(j) => j,
                None => {
                    // the m/z of a point is stored as f32: 246.108 would otherwise print as 246.10800170898438
                    let q3 = (q3 * 1e3).round() / 1e3;
                    tr.push(Transition {
                        q1: r.q1,
                        q3,
                        ce: r.ce,
                        polarity: r.polarity,
                        time: Vec::new(),
                        intensity: Vec::new(),
                    });
                    let key = (
                        r.polarity,
                        ce_bits,
                        cell(r.q1, Q1_TOLERANCE),
                        cell(q3, Q3_TOLERANCE),
                    );
                    let at = cells.partition_point(|e| e.0 <= key);
                    cells.insert(at, (key, tr.len() - 1));
                    tr.len() - 1
                }
            };
            tr[j].time.push(r.rt);
            tr[j].intensity.push(y);
        }
    }
    Ok(tr)
}

fn chromatogram_of((index, t): (usize, Transition)) -> Chromatogram {
    Chromatogram {
        index,
        id: id_di(&t),
        kind: ChromKind::Srm,
        q1: Some(t.q1),
        q3: Some(t.q3),
        unit: UNITS.into(),
        time: t.time,
        intensity: t.intensity,
    }
}

/// The collision energy and the polarity of the transitions that the scans do not give, from the table of the method. Transitions that the
/// table has under two polarities (or none) keep what the scans say.
fn complete_from_method(m: &str, tr: &mut [Transition]) {
    let table = transitions_of_the_method(m);
    for t in tr.iter_mut() {
        let mut rows = table.iter().filter(|(q1, q3, _, _)| {
            (q1 - t.q1).abs() <= Q1_TOLERANCE && (q3 - t.q3).abs() <= Q3_TOLERANCE
        });
        let (Some(&(_, _, ce, pol)), None) = (rows.next(), rows.next()) else {
            continue;
        };
        t.ce = t.ce.or(ce);
        if pol != 0 {
            t.polarity = pol;
        }
    }
}

/// `SRM SIC Q1=… Q3=…`, then ` ce=…` and ` polarity=negative` when they are known.
fn id_di(t: &Transition) -> String {
    let mut id = format!("SRM SIC Q1={} Q3={}", t.q1, t.q3);
    if let Some(ce) = t.ce {
        id.push_str(&format!(" ce={ce}"));
    }
    if t.polarity < 0 {
        id.push_str(" polarity=negative");
    }
    id
}

fn scan_srm(v: &ScanEntry) -> bool {
    v.livello == 2 && v.precursore.is_some() && srm_filter(&v.filtro)
}

impl Reader for SrmFromScans {
    fn format(&self) -> Format {
        self.inner.format()
    }
    fn samples(&self) -> &[Sample] {
        self.inner.samples()
    }
    #[rustfmt::skip]    fn unindexed(&self) -> (usize, usize) { self.inner.unindexed() }
    #[rustfmt::skip]    fn listing(&mut self) -> mzlab_core::readers::Listing { self.inner.listing() }
    fn missing(&mut self, c: usize) -> usize {
        self.inner.missing(c)
    }
    fn refused(&mut self, c: usize) -> Option<mzlab_core::Error> {
        self.inner.refused(c)
    }
    fn losses(&mut self, c: usize) -> Result<Losses> {
        self.inner.losses(c)
    }
    // The account `conversion/1` gives of the mzML is the reader's own: the wrapper adds traces, not gaps.
    fn not_carried(&self) -> &'static [(&'static str, &'static str)] {
        self.inner.not_carried()
    }
    fn index(&mut self, c: usize) -> Result<&[ScanEntry]> {
        self.inner.index(c)
    }
    fn index_without_tic(&mut self, c: usize) -> Result<&[ScanEntry]> {
        self.inner.index_without_tic(c)
    }
    fn scan(&mut self, c: usize, k: usize) -> Result<Spectrum> {
        self.inner.scan(c, k)
    }
    fn scan_data(&mut self, c: usize, k: usize) -> Result<Spectrum> {
        self.inner.scan_data(c, k)
    }
    // the profile points of a Thermo scan: without this the wrapper answers `None` and `--peaks profile` refuses a file that has them
    fn scan_profile(&mut self, c: usize, k: usize) -> Result<Option<Spectrum>> {
        self.inner.scan_profile(c, k)
    }
    fn scan_header(&mut self, c: usize, k: usize) -> Result<Vec<Field>> {
        self.inner.scan_header(c, k)
    }
    fn chromatograms(&mut self, c: usize) -> Result<Vec<ChromatogramEntry>> {
        let mut v = self.inner.chromatograms(c)?;
        let extra = self.traces(c)?;
        v.extend(extra.iter().map(|t| ChromatogramEntry {
            id: t.id.clone(),
            tipo: t.kind,
            unita: t.unit.clone(),
        }));
        Ok(v)
    }
    fn chromatogram(&mut self, c: usize, id: &str) -> Result<Chromatogram> {
        if let Some(t) = self.traces(c)?.iter().find(|t| t.id == id) {
            return Ok(t.clone());
        }
        self.inner.chromatogram(c, id)
    }
    fn dad_map(&mut self, c: usize) -> Result<Option<String>> {
        self.inner.dad_map(c)
    }
    fn dad_spectrum(&mut self, c: usize, rt0: f64, rt1: f64) -> Result<Option<String>> {
        self.inner.dad_spectrum(c, rt0, rt1)
    }
    fn dad_wavelength(&mut self, c: usize, nm0: f64, nm1: f64) -> Result<Option<String>> {
        self.inner.dad_wavelength(c, nm0, nm1)
    }
    fn dad_propose(&mut self, c: usize, rt0: f64, rt1: f64) -> Result<Option<String>> {
        self.inner.dad_propose(c, rt0, rt1)
    }
    #[cfg(any(not(target_family = "wasm"), feature = "sciex"))]
    fn dad_data(&mut self, c: usize) -> Result<Option<mzlab_core::wiff::dad::DadData>> {
        self.inner.dad_data(c)
    }
    fn method(&mut self, c: usize) -> Result<String> {
        self.inner.method(c)
    }
    fn mzml_header(&mut self, c: usize) -> Result<Option<Header>> {
        self.inner.mzml_header(c)
    }
    // the light header of the scan table (a Thermo `.raw` does not hash the whole file for it)
    fn table_header(&mut self, c: usize) -> Result<Option<Header>> {
        self.inner.table_header(c)
    }
    fn extra_mzml(&self, s: &Spectrum) -> SpectrumExtra {
        self.inner.extra_mzml(s)
    }
    fn scan_extra(&mut self, c: usize, k: usize, s: &Spectrum) -> SpectrumExtra {
        self.inner.scan_extra(c, k, s)
    }
    #[cfg(feature = "sciex")]
    fn variant(&mut self, c: usize) -> bool {
        self.inner.variant(c)
    }
}

/// True when sample `c` of `l` has scans that are SRM transitions.
pub fn has_srm_scans(l: &mut dyn Reader, c: usize) -> bool {
    l.index_without_tic(c)
        .map(|i| i.iter().any(scan_srm))
        .unwrap_or(false)
}

#[cfg(test)]
#[path = "srm_tests.rs"]
mod tests;
