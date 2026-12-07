//! `impl Lettore` of the Shimadzu reader (the struct is in `mod.rs`).

use mzlab_core::error::{Error, Result};
use mzlab_core::mzml::{Chromatogram, Spectrum};
use mzlab_core::mzmlwrite::{Header, SpectrumExtra};
use mzlab_core::readers::{ChromatogramEntry, Field, Format, Reader, Sample, ScanEntry};

use super::load::Fam;
use super::{meta, rec, refusal, ShimadzuReader, F32_EXACT};

impl Reader for ShimadzuReader {
    fn format(&self) -> Format {
        Format::Altro("shimadzu")
    }

    fn not_carried(&self) -> &'static [(&'static str, &'static str)] {
        use mzlab_core::conv::{IDENTITY, NOT_DECODED};
        &[
            ("oven and injector programs, GCMS Configuration, embedded .qgm method, Status curves, MS Status Data, Mass Parameters", NOT_DECODED),
            ("UV (LSS Raw Data, PDA 3D Raw Data)", NOT_DECODED),
            ("operator, computer, paths and file names", IDENTITY),
        ]
    }

    fn samples(&self) -> &[Sample] {
        &self.samples
    }

    fn index(&mut self, c: usize) -> Result<&[ScanEntry]> {
        self.one(c)?;
        Ok(&self.d.indice)
    }

    fn scan(&mut self, c: usize, k: usize) -> Result<Spectrum> {
        self.one(c)?;
        let (v, &(a, n, f)) = self
            .d
            .indice
            .get(k)
            .zip(self.d.pos.get(k))
            .ok_or_else(|| Error::new("error.badIndex").with("k", k))?;
        let r = self
            .d
            .raw
            .get(a..a + n)
            .ok_or_else(|| refusal("scan outside the raw stream"))?;
        let pts = ascending(
            (0..f.npk)
                .map(|j| {
                    let (mz, _, y) = rec::point(r, &f, j);
                    (f64::from(mz) / 20.0, y)
                })
                .collect(),
        );
        let wide = pts
            .iter()
            .any(|p| p.1 > F32_EXACT)
            .then(|| pts.iter().map(|p| p.1 as f64).collect());
        Ok(Spectrum {
            index: k,
            id: v.id.clone(),
            level: v.livello,
            rt: v.rt,
            polarity: v.polarita,
            profile: false,
            filter: v.filtro.clone(),
            precursor: None,
            mz: pts.iter().map(|p| p.0).collect(),
            intensity: pts.iter().map(|p| p.1 as f32).collect(),
            wide,
        })
    }

    fn scan_header(&mut self, c: usize, k: usize) -> Result<Vec<Field>> {
        self.one(c)?;
        let (v, &(a, _, f)) = self
            .d
            .indice
            .get(k)
            .zip(self.d.pos.get(k))
            .ok_or_else(|| Error::new("error.badIndex").with("k", k))?;
        let field = |name: &str, value: String| Field {
            name: name.into(),
            valore: value,
            unita: None,
            cv: None,
        };
        let mut out = vec![
            field("record", (k + 1).to_string()),
            field("offset", a.to_string()),
            field("TIC", v.tic.to_string()),
        ];
        if self.fam == Fam::Lc {
            out.push(field("event", (usize::from(f.ev) + 1).to_string()));
        }
        Ok(out)
    }

    fn chromatograms(&mut self, c: usize) -> Result<Vec<ChromatogramEntry>> {
        self.one(c)?;
        Ok(self
            .d
            .cromat
            .iter()
            .map(|h| ChromatogramEntry {
                id: h.id.clone(),
                tipo: h.kind,
                unita: h.unit.clone(),
            })
            .collect())
    }

    fn chromatogram(&mut self, c: usize, id: &str) -> Result<Chromatogram> {
        self.one(c)?;
        self.d
            .cromat
            .iter()
            .find(|h| h.id == id)
            .cloned()
            .ok_or_else(|| Error::new("error.badIndex").with("id", id))
    }

    fn method(&mut self, c: usize) -> Result<String> {
        self.one(c)?;
        Ok(meta::document(
            self.id(),
            self.fam,
            &self.d,
            &self.meta,
            true,
        ))
    }

    fn mzml_header(&mut self, c: usize) -> Result<Option<Header>> {
        self.one(c)?;
        Ok(Some(meta::header(self.id(), self.fam, &self.d, &self.meta)))
    }

    fn extra_mzml(&self, s: &Spectrum) -> SpectrumExtra {
        SpectrumExtra {
            sim: s.filter.contains("SIM"),
            ..SpectrumExtra::default()
        }
    }
}

/// The points of a scan in ascending m/z. Some acquisitions store them out of order and every reader of the output expects them ascending:
/// such a scan is sorted (stable: points of equal m/z keep the order of the file), any other is returned as it is.
fn ascending(mut pts: Vec<(f64, u64)>) -> Vec<(f64, u64)> {
    if pts.windows(2).any(|w| w[1].0 < w[0].0) {
        pts.sort_by(|a, b| a.0.total_cmp(&b.0));
    }
    pts
}

#[cfg(test)]
mod tests {
    use super::ascending;

    #[test]
    fn a_scan_stored_out_of_order_comes_out_ascending_with_its_intensities() {
        let got = ascending(vec![(75.0, 20), (50.0, 10), (75.0, 21), (100.0, 30)]);
        assert_eq!(got, vec![(50.0, 10), (75.0, 20), (75.0, 21), (100.0, 30)]);
        let ordered = vec![(50.0, 1), (50.0, 2), (60.0, 3)];
        assert_eq!(ascending(ordered.clone()), ordered);
    }
}
