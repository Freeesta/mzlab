//! `spectra.ms2` with a feature table: the m/z-ordered lookup (`FeatureIndex`) gives the answer of the row filter it replaced, on ties, a missing area column, an
//! empty table and unparsable cells, and tests few rows per scan. Synthetic data only.

use mzlab_core::mzml::Spectrum;
use mzlab_core::mzmlwrite::{Header, MzmlWriter};
use mzlab_feat::flow_ms2::{ms2_text, read_table, Ms2Params, Table};
use mzlab_feat::flow_ms2_index::FeatureIndex;

/// The row filter the index replaced, on the text cells (the reference of the answer).
fn oracle(t: &Table, file: &str, prec: f64, rt: f64, tol: (f64, f64)) -> Option<usize> {
    let area = t.areas.iter().find(|a| a.0 == file).map(|a| a.1);
    let num = |row: &Vec<String>, k: usize| row.get(k).and_then(|v| v.parse::<f64>().ok());
    let near = t.rows.iter().enumerate().filter(|(_, r)| {
        let (mz, rt_r) = (num(r, t.mz), num(r, t.rt));
        mz.zip(rt_r)
            .is_some_and(|(mz, x)| (mz - prec).abs() <= tol.0 && (x - rt).abs() <= tol.1)
            && area.is_none_or(|k| num(r, k).is_some_and(|a| a > 0.0))
    });
    near.min_by(|a, b| {
        let d = |r: &Vec<String>| (num(r, t.mz).unwrap_or(0.0) - prec).abs();
        d(a.1).total_cmp(&d(b.1))
    })
    .map(|x| x.0)
}

fn lookup(
    t: &Table,
    i: &FeatureIndex,
    file: &str,
    prec: f64,
    rt: f64,
    tol: (f64, f64),
) -> Option<usize> {
    let area = t.areas.iter().position(|a| a.0 == file);
    i.find(area, prec, rt, tol).0
}

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// A cell that is sometimes not a number.
fn bad(r: &mut Lcg, x: &str) -> String {
    if r.next() < 0.03 {
        "n/a".to_string()
    } else {
        x.to_string()
    }
}

#[test]
fn index_matches_the_row_filter_on_random_tables() {
    let mut r = Lcg(7);
    let mut csv = String::from("id,mz,rt,datafile:a:area,datafile:b:area\n");
    for k in 0..400 {
        // coarse grids make m/z ties and window-edge values common; some cells are not numbers
        let mz = format!("{:.2}", 200.0 + (r.next() * 40.0).floor() * 0.05);
        let rt = format!("{:.1}", (r.next() * 30.0).floor() * 0.1);
        let (mz, rt) = (bad(&mut r, &mz), bad(&mut r, &rt));
        let area = |r: &mut Lcg| match (r.next() * 4.0) as u32 {
            0 => "0".to_string(),
            1 => String::new(),
            _ => format!("{:.0}", r.next() * 1e5 + 1.0),
        };
        csv += &format!("F{k},{mz},{rt},{},{}\n", area(&mut r), area(&mut r));
    }
    let t = read_table(csv.as_bytes()).unwrap();
    let idx = FeatureIndex::new(&t);
    let tol = (0.05, 0.2);
    for _ in 0..3000 {
        let prec =
            200.0 + (r.next() * 40.0).floor() * 0.05 + if r.next() < 0.3 { tol.0 } else { 0.0 };
        let rt = (r.next() * 30.0).floor() * 0.1;
        for file in ["a", "b", "none"] {
            assert_eq!(
                lookup(&t, &idx, file, prec, rt, tol),
                oracle(&t, file, prec, rt, tol)
            );
        }
    }
}

#[test]
fn ties_go_to_the_first_row_and_an_empty_table_matches_nothing() {
    let t = read_table(b"id,mz,rt\nB,300.01,1.0\nA,299.99,1.0\nC,300.01,1.0\n").unwrap();
    let i = FeatureIndex::new(&t);
    // 300.00 is as close to A as to B: the first row of the table (B) wins
    assert_eq!(lookup(&t, &i, "x", 300.0, 1.0, (0.02, 0.2)), Some(0));
    let e = read_table(b"id,mz,rt\n").unwrap();
    assert_eq!(
        lookup(&e, &FeatureIndex::new(&e), "x", 300.0, 1.0, (0.02, 0.2)),
        None
    );
}

#[test]
fn a_scan_tests_only_the_rows_of_its_window() {
    let mut csv = String::from("id,mz,rt\n");
    for k in 0..5000 {
        csv += &format!("F{k},{:.3},1.0\n", 100.0 + k as f64 * 0.1);
    }
    let t = read_table(csv.as_bytes()).unwrap();
    let i = FeatureIndex::new(&t);
    let (row, seen) = i.find(None, 350.0, 1.0, (0.02, 0.2));
    assert_eq!(row, Some(2500));
    assert!(seen <= 2, "tested {seen} rows of 5000");
}

fn mzml(name: &str, scans: &[(f64, f64)]) -> Vec<u8> {
    let mut w = MzmlWriter::new(
        Vec::new(),
        &Header {
            run: name.into(),
            ..Default::default()
        },
    )
    .unwrap();
    w.open_spectra(scans.len()).unwrap();
    for (i, (prec, rt)) in scans.iter().enumerate() {
        let sp = Spectrum {
            index: i,
            id: format!("scan={}", i + 1),
            level: 2,
            rt: *rt,
            polarity: 1,
            precursor: Some(*prec),
            mz: vec![prec - 18.0, prec - 44.0],
            intensity: vec![500.0, 300.0],
            ..Default::default()
        };
        w.spectrum(&sp).unwrap();
    }
    w.close_spectra().unwrap();
    w.finish().unwrap()
}

#[test]
fn mgf_ids_follow_ties_missing_area_and_empty_table() {
    let file = mzml("s1.mzML", &[(300.0, 1.0), (500.0, 1.0), (301.0, 9.0)]);
    let files = [("s1.mzML", &file[..])];
    let p = Ms2Params::from_params(&[]);
    let ids = |table: &str| -> Vec<String> {
        let mgf = ms2_text(&p, &files, Some(table.as_bytes())).unwrap();
        mgf.lines()
            .filter_map(|l| l.strip_prefix("SPECTRUMID="))
            .map(String::from)
            .collect()
    };
    // a tie goes to the first row; no area column for the file accepts every row
    assert_eq!(ids("id,mz,rt\nB,300.01,1.0\nA,299.99,1.0\n"), ["B"]);
    // the area column of the file decides: zero or empty area is absent
    assert_eq!(
        ids("id,mz,rt,datafile:s1:area\nB,300.01,1.0,0\nA,299.99,1.0,5\n"),
        ["A"]
    );
    // unparsable m/z or RT never matches, a row 20 Da away does not either
    assert_eq!(
        ids("id,mz,rt\nB,x,1.0\nC,300.0,y\nD,320.0,1.0\n"),
        Vec::<String>::new()
    );
    assert!(ids("id,mz,rt\n").is_empty());
}
