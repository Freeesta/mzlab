//! A reader whose profile scans are reduced to one point per peak (`centroidi`, MS:1000035), as the conversion of a SCIEX `.wiff` with `centroid`
//! does (`wiff::Wiff::to_mzml_progress`): the parameters of each sample come from at most 64 equally spaced scans of its index (`centroids::estimate`).
//! Everything else is the reader's.

use crate::centroids::{self, Buf, Params};
use crate::error::Result;
use crate::mzml::{Chromatogram, Spectrum};
use crate::mzmlwrite::{Header, SpectrumExtra};
use crate::readers::{ChromatogramEntry, Field, Format, Reader, Sample, ScanEntry};

pub struct Centroidato {
    l: Box<dyn Reader>,
    params: Vec<Option<Params>>,
    buf: Buf,
    /// The scan last given by `grezza`, kept for the `scansione` that asks for the same one (the two versions of an index from one decoding).
    last: Option<(usize, usize, Spectrum)>,
}

impl Centroidato {
    pub fn nuovo(l: Box<dyn Reader>) -> Centroidato {
        let n = l.samples().len();
        Centroidato {
            l,
            params: vec![None; n],
            buf: Buf::default(),
            last: None,
        }
    }

    /// The reader underneath: the one of the version with the scans as the file has them (profile stays profile).
    pub fn simple(&mut self) -> &mut dyn Reader {
        &mut *self.l
    }

    /// Scan `k` of sample `c` as the reader gives it, decoded now and kept: the next `scansione(c, k)` centroids this one instead of decoding it again.
    pub fn grezza(&mut self, c: usize, k: usize) -> Result<Spectrum> {
        let s = self.l.scan(c, k)?;
        self.last = Some((c, k, s.clone()));
        Ok(s)
    }

    fn params(&mut self, c: usize) -> Result<Params> {
        if let Some(Some(p)) = self.params.get(c) {
            return Ok(p.clone());
        }
        let p = stima(&mut *self.l, c)?.params;
        if let Some(slot) = self.params.get_mut(c) {
            *slot = Some(p.clone());
        }
        Ok(p)
    }
}

/// The estimate of the peak picking of sample `c` on at most 64 equally spaced scans of its index (`peaks` 0: the width is the fallback).
pub(crate) fn stima(l: &mut dyn Reader, c: usize) -> Result<centroids::Estimate> {
    let len = l.index(c)?.len();
    let n = len.min(64);
    let mut scans = Vec::new();
    for i in 0..n {
        // the estimate is made on the points it will reduce: the profile, not the maker's centroids of a reader that keeps both
        let s = match crate::readers_mzml::profile_of(l, c, i * len / n)? {
            Some(s) => s,
            None => l.scan(c, i * len / n)?,
        };
        let y = s
            .wide
            .unwrap_or_else(|| s.intensity.iter().map(|&v| f64::from(v)).collect());
        scans.push((s.mz, y));
    }
    let refs: Vec<(&[f64], &[f64])> = scans
        .iter()
        .map(|(a, b)| (a.as_slice(), b.as_slice()))
        .collect();
    Ok(centroids::estimate(&refs, 0.7))
}

/// `s` as centroids when it is a profile scan, with the parameters `p`; a scan already centroided stays as it is. Gives its centroids flagged
/// (merged, saturated).
pub(crate) fn picchi(s: &mut Spectrum, p: &Params, buf: &mut Buf) -> (usize, usize) {
    if !s.profile {
        return (0, 0);
    }
    let y = s
        .wide
        .take()
        .unwrap_or_else(|| s.intensity.iter().map(|&v| f64::from(v)).collect());
    let cs = centroids::centroids(&s.mz, &y, p, buf);
    let flagged = |f: u8| cs.iter().filter(|c| c.flags & f != 0).count();
    let counts = (flagged(centroids::MERGED), flagged(centroids::SATURATED));
    s.mz = cs.iter().map(|c| c.mz).collect();
    let v: Vec<f64> = cs.iter().map(|c| c.value).collect();
    s.intensity = v.iter().map(|&x| narrow(x)).collect();
    s.wide = Some(v);
    s.profile = false;
    counts
}

/// The intensity kept in 32 bits, as the mzML of the conversion writes it.
#[allow(clippy::cast_possible_truncation)]
fn narrow(x: f64) -> f32 {
    x as f32
}

impl Reader for Centroidato {
    fn worker_cache_bytes(&self) -> usize {
        self.l.worker_cache_bytes()
    }
    fn format(&self) -> Format {
        self.l.format()
    }
    fn samples(&self) -> &[Sample] {
        self.l.samples()
    }
    fn index(&mut self, c: usize) -> Result<&[ScanEntry]> {
        self.l.index(c)
    }
    fn index_without_tic(&mut self, c: usize) -> Result<&[ScanEntry]> {
        self.l.index_without_tic(c)
    }
    // Centroid estimation is serial and must never pass through an uncentroided worker result.
    fn worker_scan(&mut self, _c: usize, _k: usize, _input_limit: usize) -> Option<Spectrum> {
        None
    }
    fn scan(&mut self, c: usize, k: usize) -> Result<Spectrum> {
        let mut s = match self.last.take() {
            Some((cc, kk, s)) if cc == c && kk == k => s,
            _ => self.l.scan(c, k)?,
        };
        if s.profile {
            let p = self.params(c)?;
            picchi(&mut s, &p, &mut self.buf);
        }
        Ok(s)
    }
    fn scan_header(&mut self, c: usize, k: usize) -> Result<Vec<Field>> {
        self.l.scan_header(c, k)
    }
    fn chromatograms(&mut self, c: usize) -> Result<Vec<ChromatogramEntry>> {
        self.l.chromatograms(c)
    }
    fn missing(&mut self, c: usize) -> usize {
        self.l.missing(c)
    }
    fn refused(&mut self, c: usize) -> Option<crate::Error> {
        self.l.refused(c)
    }
    fn losses(&mut self, c: usize) -> Result<crate::readers::Losses> {
        self.l.losses(c)
    }
    fn chromatogram(&mut self, c: usize, id: &str) -> Result<Chromatogram> {
        self.l.chromatogram(c, id)
    }
    fn method(&mut self, c: usize) -> Result<String> {
        self.l.method(c)
    }
    /// The header of the reader, marked as centroided (the step of the processing the mzML names).
    fn mzml_header(&mut self, c: usize) -> Result<Option<Header>> {
        let h = self.l.mzml_header(c)?;
        Ok(h.map(|h| Header {
            centroided: true,
            ..h
        }))
    }
    fn table_header(&mut self, c: usize) -> Result<Option<Header>> {
        let h = self.l.table_header(c)?;
        Ok(h.map(|h| Header {
            centroided: true,
            ..h
        }))
    }
    /// The vendor's own profile points are not reduced: the inner reader answers.
    fn scan_profile(&mut self, c: usize, k: usize) -> Result<Option<Spectrum>> {
        self.l.scan_profile(c, k)
    }
    fn dad_map(&mut self, c: usize) -> Result<Option<String>> {
        self.l.dad_map(c)
    }
    fn dad_spectrum(&mut self, c: usize, rt0: f64, rt1: f64) -> Result<Option<String>> {
        self.l.dad_spectrum(c, rt0, rt1)
    }
    fn dad_wavelength(&mut self, c: usize, nm0: f64, nm1: f64) -> Result<Option<String>> {
        self.l.dad_wavelength(c, nm0, nm1)
    }
    #[rustfmt::skip]    fn dad_propose(&mut self, c: usize, rt0: f64, rt1: f64) -> Result<Option<String>> { self.l.dad_propose(c, rt0, rt1) }
    #[cfg(any(not(target_family = "wasm"), feature = "sciex", feature = "mappa-dad"))]
    fn dad_data(&mut self, c: usize) -> Result<Option<crate::wiff::dad::DadData>> {
        self.l.dad_data(c)
    }
    fn not_carried(&self) -> &'static [(&'static str, &'static str)] {
        self.l.not_carried()
    }
    #[rustfmt::skip]    fn unindexed(&self) -> (usize, usize) { self.l.unindexed() }
    #[rustfmt::skip]    fn decoded_elsewhere(&mut self, c: usize) -> Result<()> { self.l.decoded_elsewhere(c) }
    #[rustfmt::skip]    fn listing(&mut self) -> crate::readers::Listing { self.l.listing() }
    #[cfg(feature = "sciex")]
    fn variant(&mut self, c: usize) -> bool {
        self.l.variant(c)
    }
    fn extra_mzml(&self, s: &Spectrum) -> SpectrumExtra {
        self.l.extra_mzml(s)
    }
    fn scan_extra(&mut self, c: usize, k: usize, s: &Spectrum) -> SpectrumExtra {
        self.l.scan_extra(c, k, s)
    }
    fn row_extra(&mut self, c: usize, k: usize, s: &Spectrum) -> SpectrumExtra {
        self.l.row_extra(c, k, s)
    }
}

/// `l` with its profile scans as centroids.
pub fn centroidato(l: Box<dyn Reader>) -> Box<dyn Reader> {
    Box::new(Centroidato::nuovo(l))
}

#[cfg(test)]
mod tests;
