//! MS2 exports of the features that have a spectrum: the MGF that FBMN reads (`FEATURE_ID` links a block to the row of the table) and the `.ms` of
//! SIRIUS 6. The spectra come from the caller (`ms2spec`): one per row of `Ctx::rows`, `None` where the row has none. Spectra and areas only; the
//! programs of the destination do their own search.

use crate::export::{fix, Ctx};
use crate::export_write::{collect, CHUNK};
use mzlab_core::specwrite::{sirius_compound, Ms2Block, SiriusCompound, SIRIUS_HEADER};

/// The MS2 spectrum chosen for a row.
#[derive(Debug, Clone, PartialEq)]
pub struct Ms2 {
    /// m/z of the precursor as the scan declares it (centre of the isolation window).
    pub prec: f64,
    pub mz: Vec<f64>,
    pub it: Vec<f64>,
    /// Files in which the row has an MS2.
    pub files: u32,
}

fn mode(polarity: i8) -> (&'static str, &'static str) {
    if polarity < 0 {
        ("1-", "Negative")
    } else {
        ("1+", "Positive")
    }
}

fn peaks(out: &mut Lines, s: &Ms2) {
    for (m, y) in s.mz.iter().zip(&s.it) {
        out.push(format!("{} {}", fix(*m, 5), fix(*y, 1)));
    }
}

/// Joins lines with `\n` (and a last one) and hands them to `emit` in pieces.
struct Lines<'a> {
    buf: String,
    emit: &'a mut dyn FnMut(&str),
}

impl Lines<'_> {
    fn push(&mut self, l: impl AsRef<str>) {
        self.buf.push_str(l.as_ref());
        self.buf.push('\n');
    }
    fn many<S: AsRef<str>>(&mut self, ls: impl IntoIterator<Item = S>) {
        ls.into_iter().for_each(|l| self.push(l));
    }
    fn flush(&mut self) {
        if self.buf.len() >= CHUNK {
            (self.emit)(&self.buf);
            self.buf.clear();
        }
    }
    fn end(mut self) {
        (self.emit)(&self.buf);
        self.buf.clear();
    }
}

/// MGF with one block per row that has a spectrum; the comment lines (`#`) say what table it comes from.
pub fn mgf(c: &Ctx, spectra: &[Option<Ms2>]) -> String {
    collect(|e| mgf_to(c, spectra, e))
}

/// `mgf` in pieces through `emit`.
pub fn mgf_to(c: &Ctx, spectra: &[Option<Ms2>], emit: &mut dyn FnMut(&str)) {
    mgf_with(c, spectra, None, emit);
}

/// The MGF of a unit-resolution table: the same blocks, with a comment that tells the destination the masses are nominal (chosen explicitly, never by default).
pub fn mgf_unit(c: &Ctx, spectra: &[Option<Ms2>]) -> String {
    collect(|e| mgf_unit_to(c, spectra, e))
}

/// `mgf_unit` in pieces through `emit`.
pub fn mgf_unit_to(c: &Ctx, spectra: &[Option<Ms2>], emit: &mut dyn FnMut(&str)) {
    mgf_with(
        c,
        spectra,
        Some("# unit resolution, tolerance 0.5 Da"),
        emit,
    );
}

fn mgf_with(c: &Ctx, spectra: &[Option<Ms2>], note: Option<&str>, emit: &mut dyn FnMut(&str)) {
    let (charge, ionmode) = mode(c.polarity);
    let mut out = Lines {
        buf: String::new(),
        emit,
    };
    out.many(c.header());
    out.many(note);
    for (&r, s) in c.rows().iter().zip(spectra) {
        let Some(s) = s.as_ref().filter(|s| !s.mz.is_empty()) else {
            continue;
        };
        let id = c.table.id(r);
        let prec = if s.prec > 0.0 { s.prec } else { c.table.mz[r] };
        out.many([
            "BEGIN IONS".to_string(),
            format!("FEATURE_ID={id}"),
            format!("PEPMASS={prec:.4}"),
            format!("SCANS={id}"),
        ]);
        out.many([
            format!("RTINSECONDS={:.2}", c.table.rt[r] * 60.0),
            format!("CHARGE={charge}"),
            "MSLEVEL=2".to_string(),
            format!("IONMODE={ionmode}"),
        ]);
        if s.files > 0 {
            out.push(format!("MERGED_ACROSS_N_SAMPLES={}", s.files));
        }
        peaks(&mut out, s);
        out.push("END IONS");
        out.flush();
    }
    out.end();
}

/// SIRIUS 6 `.ms`: one compound per row with a spectrum, named after the row (`feature_<id>`), no formula (SIRIUS finds it).
pub fn sirius(c: &Ctx, spectra: &[Option<Ms2>]) -> String {
    collect(|e| sirius_to(c, spectra, e))
}

/// `sirius` in pieces through `emit`.
pub fn sirius_to(c: &Ctx, spectra: &[Option<Ms2>], emit: &mut dyn FnMut(&str)) {
    let ion = if c.polarity < 0 { "[M-H]-" } else { "[M+H]+" };
    let mut out = Lines {
        buf: String::new(),
        emit,
    };
    out.push(SIRIUS_HEADER);
    out.many(c.header());
    for (&r, s) in c.rows().iter().zip(spectra) {
        let Some(s) = s.as_ref().filter(|s| !s.mz.is_empty()) else {
            continue;
        };
        let mass = if s.prec > 0.0 { s.prec } else { c.table.mz[r] };
        // the compound block is the one the spectrum-panel export writes (`mzlab_core::specwrite`), so the two files cannot drift
        let peaks: Vec<(f64, f64)> = s.mz.iter().copied().zip(s.it.iter().copied()).collect();
        let name = format!("feature_{}", c.table.id(r));
        let mut block = String::new();
        let ms2 = [Ms2Block { collision: None, peaks: &peaks }];
        sirius_compound(&mut block, &SiriusCompound { name: &name, mass, ion, formula: None, rt_min: Some(c.table.rt[r]), ms1: &[], ms2: &ms2 });
        out.buf.push_str(&block);
        out.flush();
    }
    out.end();
}
