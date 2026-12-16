//! The guard every reader is opened through (`readers::open` of the engine, `open_bare` of mzlab-lettori, the single-sample `.wiff` opens of both
//! modules): a retention time, TIC, m/z, intensity or chromatogram point that is NaN or infinite is a damaged file
//! (`err.file.nonFinite`, `err.file.nonFiniteTrace`, with the scan or trace and what is wrong), never a number passed on to the index, the charts or the mzML. A finite but odd value (negative RT, RT out
//! of order) is the file's own and goes through. A scan whose data do not decode, or decode to an implausible array (`readers::plausible`), is noted
//! and counted in `losses` (`readers::Skips` leaves it out).
use crate::error::{Error, Result};
use crate::mzml::{Chromatogram, Spectrum};
use crate::mzmlwrite::{Header, SpectrumExtra};
use crate::readers::{
    damages_one, ChromatogramEntry, Field, FileSet, Format, Limits, Losses, Reader, Sample,
    ScanEntry, SPECTRUM_DAMAGED,
};

pub struct Finished {
    inner: Box<dyn Reader>,
    /// The samples whose index has been checked (an index is read once and asked for many times).
    seen: Vec<bool>,
    /// (sample, scan) whose data did not decode (`readers::damages_one`): left out of a whole-sample read, counted in `losses`.
    damaged: Vec<(usize, usize)>,
}

impl Finished {
    pub fn new(inner: Box<dyn Reader>) -> Self {
        Finished {
            inner,
            seen: Vec::new(),
            damaged: Vec::new(),
        }
    }
    /// Notes scan `k` of sample `c` when its read failed with `e` because its data do not decode (one copy: three readers call it).
    #[inline(never)]
    fn note(&mut self, (c, k): (usize, usize), e: Option<&crate::Error>) {
        if e.is_some_and(damages_one) && !self.damaged.contains(&(c, k)) {
            self.damaged.push((c, k));
        }
    }
}

/// A SCIEX pair opened for sample `c` only (`wiff::reader::open_only`), behind the guard: the index worker of the site's engine and of the readers
/// module open a `.wiff` this way, the registry (`readers::open`, `open_bare`) for every sample.
pub fn wiff_sample(fs: FileSet, limits: &Limits, c: usize) -> Result<Box<dyn Reader>> {
    #[cfg(feature = "wiff-reader")]
    {
        let l = crate::wiff::reader::open_only(fs, limits, Some(c))?;
        Ok(Box::new(Finished::new(l)))
    }
    #[cfg(not(feature = "wiff-reader"))]
    {
        let _ = (limits, c);
        Err(fs.not_accepted())
    }
}

fn broken(location: &str, who: &str, what: &str, v: f64) -> Error {
    let (key, param) = if location == "scan" {
        ("err.file.nonFinite", "scan")
    } else {
        ("err.file.nonFiniteTrace", "trace")
    };
    Error::new(key)
        .with(param, who)
        .with("what", what)
        .with("value", v)
}

fn spectrum(s: Result<Spectrum>, k: usize) -> Result<Spectrum> {
    let s = s?;
    let who = || {
        if s.id.is_empty() {
            (k + 1).to_string()
        } else {
            s.id.clone()
        }
    };
    if !s.rt.is_finite() {
        return Err(broken("scan", &who(), "rt", s.rt));
    }
    if let Some(v) = s.mz.iter().find(|x| !x.is_finite()) {
        return Err(broken("scan", &who(), "mz", *v));
    }
    if let Some(v) = s.intensity.iter().find(|x| !x.is_finite()) {
        return Err(broken("scan", &who(), "intensity", f64::from(*v)));
    }
    if let Some(v) = s.wide.iter().flatten().find(|x| !x.is_finite()) {
        return Err(broken("scan", &who(), "intensity", *v));
    }
    // junk bytes that decode to finite numbers no instrument writes: the scan is damaged (left out and counted), never data
    if let Some(check) = crate::readers::plausible::implausible(&s) {
        return Err(Error::new("err.file.scanImplausible")
            .with("scan", who())
            .with("check", check));
    }
    Ok(s)
}

impl Reader for Finished {
    fn format(&self) -> Format {
        self.inner.format()
    }
    fn samples(&self) -> &[Sample] {
        self.inner.samples()
    }
    fn index(&mut self, c: usize) -> Result<&[ScanEntry]> {
        if !self.seen.get(c).copied().unwrap_or(false) {
            for v in self.inner.index(c)? {
                for (what, x) in [("rt", v.rt), ("tic", v.tic)] {
                    if !x.is_finite() {
                        return Err(broken("scan", &v.id, what, x));
                    }
                }
            }
            if self.seen.len() <= c {
                self.seen.resize(c + 1, false);
            }
            self.seen[c] = true;
        }
        self.inner.index(c)
    }
    // the same check on the rows the reader gives; `visti` stays unset, the full rows of `indice` are checked when asked for
    fn index_without_tic(&mut self, c: usize) -> Result<&[ScanEntry]> {
        if !self.seen.get(c).copied().unwrap_or(false) {
            for v in self.inner.index_without_tic(c)? {
                for (what, x) in [("rt", v.rt), ("tic", v.tic)] {
                    if !x.is_finite() {
                        return Err(broken("scan", &v.id, what, x));
                    }
                }
            }
        }
        self.inner.index_without_tic(c)
    }
    fn worker_cache_bytes(&self) -> usize {
        self.inner.worker_cache_bytes()
    }
    fn worker_scan(&mut self, c: usize, k: usize, limit: usize) -> Option<Spectrum> {
        let s = self.inner.worker_scan(c, k, limit)?;
        spectrum(Ok(s), k).ok()
    }
    fn scan(&mut self, c: usize, k: usize) -> Result<Spectrum> {
        let s = spectrum(self.inner.scan(c, k), k);
        self.note((c, k), s.as_ref().err());
        s
    }
    fn scan_data(&mut self, c: usize, k: usize) -> Result<Spectrum> {
        let s = spectrum(self.inner.scan_data(c, k), k);
        self.note((c, k), s.as_ref().err());
        s
    }
    fn scan_profile(&mut self, c: usize, k: usize) -> Result<Option<Spectrum>> {
        let s = self
            .inner
            .scan_profile(c, k)
            .and_then(|s| s.map(|s| spectrum(Ok(s), k)).transpose());
        self.note((c, k), s.as_ref().err());
        s
    }
    fn scan_header(&mut self, c: usize, k: usize) -> Result<Vec<Field>> {
        self.inner.scan_header(c, k)
    }
    fn chromatograms(&mut self, c: usize) -> Result<Vec<ChromatogramEntry>> {
        self.inner.chromatograms(c)
    }
    fn chromatogram(&mut self, c: usize, id: &str) -> Result<Chromatogram> {
        let t = self.inner.chromatogram(c, id)?;
        if let Some(v) = t.time.iter().find(|x| !x.is_finite()) {
            return Err(broken("trace", id, "time", *v));
        }
        if let Some(v) = t.intensity.iter().find(|x| !x.is_finite()) {
            return Err(broken("trace", id, "intensity", *v));
        }
        Ok(t)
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
    #[cfg(any(not(target_family = "wasm"), feature = "sciex", feature = "mappa-dad"))]
    fn dad_data(&mut self, c: usize) -> Result<Option<crate::wiff::dad::DadData>> {
        self.inner.dad_data(c)
    }
    fn method(&mut self, c: usize) -> Result<String> {
        self.inner.method(c)
    }
    fn mzml_header(&mut self, c: usize) -> Result<Option<Header>> {
        self.inner.mzml_header(c)
    }
    fn table_header(&mut self, c: usize) -> Result<Option<Header>> {
        self.inner.table_header(c)
    }
    fn extra_mzml(&self, s: &Spectrum) -> SpectrumExtra {
        self.inner.extra_mzml(s)
    }
    fn scan_extra(&mut self, c: usize, k: usize, s: &Spectrum) -> SpectrumExtra {
        self.inner.scan_extra(c, k, s)
    }
    fn row_extra(&mut self, c: usize, k: usize, s: &Spectrum) -> SpectrumExtra {
        self.inner.row_extra(c, k, s)
    }
    fn not_carried(&self) -> &'static [(&'static str, &'static str)] {
        self.inner.not_carried()
    }
    #[rustfmt::skip]    fn unindexed(&self) -> (usize, usize) { self.inner.unindexed() }
    #[rustfmt::skip]    fn listing(&mut self) -> crate::readers::Listing { self.inner.listing() }
    fn missing(&mut self, c: usize) -> usize {
        self.inner.missing(c)
    }
    fn refused(&mut self, c: usize) -> Option<crate::Error> {
        self.inner.refused(c)
    }
    // the spectra left out because their data do not decode count as not read; a cut file keeps its own cause
    fn losses(&mut self, c: usize) -> Result<Losses> {
        let mut l = self.inner.losses(c)?;
        let bad = self.damaged.iter().filter(|d| d.0 == c).count();
        if bad > 0 && !l.partial() {
            l.cause = SPECTRUM_DAMAGED;
        }
        l.read = l.read.saturating_sub(bad);
        Ok(l)
    }
    #[cfg(feature = "sciex")]
    fn variant(&mut self, c: usize) -> bool {
        self.inner.variant(c)
    }
}
