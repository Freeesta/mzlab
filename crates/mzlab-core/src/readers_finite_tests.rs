// The index guard of `readers_finite::Finished`: a row with a NaN RT or TIC among usable rows is kept and counted, not a refusal of the file.
use super::*;
use crate::mzml::ChromKind;

struct Fake(Vec<Sample>, Vec<ScanEntry>);

impl Reader for Fake {
    fn format(&self) -> Format {
        Format::Altro("finto")
    }
    fn samples(&self) -> &[Sample] {
        &self.0
    }
    fn index(&mut self, _: usize) -> Result<&[ScanEntry]> {
        Ok(&self.1)
    }
    fn scan(&mut self, _: usize, k: usize) -> Result<Spectrum> {
        Ok(Spectrum {
            index: k,
            id: format!("scan={k}"),
            level: 1,
            rt: 0.5,
            polarity: 1,
            profile: false,
            filter: "f".into(),
            precursor: None,
            mz: vec![100.0, 200.0],
            intensity: vec![1.5, 2.5],
            wide: None,
        })
    }
    fn scan_header(&mut self, _: usize, _: usize) -> Result<Vec<Field>> {
        Ok(Vec::new())
    }
    fn chromatograms(&mut self, _: usize) -> Result<Vec<ChromatogramEntry>> {
        Ok(Vec::new())
    }
    fn chromatogram(&mut self, _: usize, id: &str) -> Result<Chromatogram> {
        Ok(Chromatogram {
            index: 0,
            id: id.into(),
            kind: ChromKind::Tic,
            q1: None,
            q3: None,
            unit: "u".into(),
            time: Vec::new(),
            intensity: Vec::new(),
        })
    }
    fn method(&mut self, _: usize) -> Result<String> {
        Ok("{}".into())
    }
}

fn row(k: usize, rt: f64, tic: f64) -> ScanEntry {
    ScanEntry {
        id: format!("scan={k}"),
        rt,
        livello: 1,
        polarita: 1,
        tic,
        base_peak: None,
        filtro: "f".into(),
        precursore: None,
        position: None,
    }
}

fn guard(rows: Vec<ScanEntry>) -> Finished {
    let n = rows.len();
    let sample = Sample {
        id: 1,
        name: "a".into(),
        scansioni: n,
        size: None,
    };
    Finished::new(Box::new(Fake(vec![sample], rows)))
}

#[test]
fn one_bad_row_is_kept_without_tic_and_counted_the_others_are_read() {
    let mut g = guard(vec![
        row(0, 0.1, 5.0),
        row(1, f64::NAN, 6.0),
        row(2, 0.3, f64::INFINITY),
        row(3, 0.4, 8.0),
    ]);
    let rows = g.index(0).unwrap().to_vec();
    assert_eq!(rows.len(), 4);
    // the row of a NaN RT takes the RT before it, the infinite TIC becomes 0; the good rows are as they were
    assert_eq!((rows[1].rt, rows[1].tic), (0.1, 6.0));
    assert_eq!((rows[2].rt, rows[2].tic), (0.3, 0.0));
    assert_eq!((rows[0].rt, rows[3].tic), (0.1, 8.0));
    // their scans are not read, the others are
    assert_eq!(g.scan(0, 1).unwrap_err().key, "err.file.nonFinite");
    assert_eq!(g.scan(0, 2).unwrap_err().key, "err.file.nonFinite");
    assert!(g.scan(0, 0).is_ok() && g.scan(0, 3).is_ok());
    // and the read says so: 2 of 4 not read, cause warn.file.damaged
    let l = g.losses(0).unwrap();
    assert_eq!((l.declared, l.read, l.cause), (4, 2, SPECTRUM_DAMAGED));
    // asked again, the same rows
    assert_eq!(g.index(0).unwrap(), rows.as_slice());
}

#[test]
fn an_index_with_no_usable_row_is_still_refused() {
    let mut g = guard(vec![row(0, f64::NAN, 1.0), row(1, 0.2, f64::NAN)]);
    assert_eq!(g.index(0).unwrap_err().key, "err.file.nonFinite");
    // a clean index is untouched
    let mut ok = guard(vec![row(0, 0.1, 1.0), row(1, 0.2, 2.0)]);
    assert_eq!(ok.index(0).unwrap().len(), 2);
    assert_eq!(ok.losses(0).unwrap().read, 2);
}
