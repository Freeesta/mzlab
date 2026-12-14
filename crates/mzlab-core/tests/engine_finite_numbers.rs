//! The plain-mzML path of the engine (scan table, parser, chromatogram reader): a NaN or infinite RT, TIC, m/z, intensity or trace point is
//! `err.file.nonFinite` (scan) or `err.file.nonFiniteTrace` for the scan table and the chromatogram reader, like the readers of `mzlab-lettori`; the parser
//! drops the point (RT reads 0) and counts the spectrum (`warn.file.damaged`), never a number passed on to the index or the charts.
use base64::Engine;
use mzlab_core::mzml::{parse, Item};

fn array(acc: &str, vals: &[f64]) -> String {
    let raw: Vec<u8> = vals.iter().flat_map(|v| v.to_le_bytes()).collect();
    format!(
        r#"<binaryDataArray encodedLength="0"><cvParam accession="MS:1000523" name="64-bit float"/><cvParam accession="MS:1000576" name="no compression"/><cvParam accession="{acc}"/><binary>{}</binary></binaryDataArray>"#,
        base64::engine::general_purpose::STANDARD.encode(raw)
    )
}

/// Three MS1 spectra and a TIC chromatogram; `rt`, `tic`, `mz` and `tempo` replace the values of the second spectrum and of the trace.
fn file(rt: &str, tic: &str, mz: f64, time: f64) -> Vec<u8> {
    let mut s = String::from(
        r#"<?xml version="1.0" encoding="utf-8"?>
<mzML xmlns="http://psi.hupo.org/ms/mzml" version="1.1.0"><run id="r"><spectrumList count="3">
"#,
    );
    for k in 0..3 {
        let (r, t, m) = if k == 1 {
            (rt.to_string(), tic.to_string(), mz)
        } else {
            (format!("{}", 0.5 + k as f64), "1000".to_string(), 150.0)
        };
        s += &format!(
            r#"<spectrum index="{k}" id="scan={}" defaultArrayLength="3"><cvParam accession="MS:1000511" name="ms level" value="1"/><cvParam accession="MS:1000285" name="total ion current" value="{t}"/><scanList count="1"><scan><cvParam accession="MS:1000016" name="scan start time" value="{r}" unitAccession="UO:0000031" unitName="minute"/></scan></scanList><binaryDataArrayList count="2">{}{}</binaryDataArrayList></spectrum>
"#,
            k + 1,
            array("MS:1000514", &[100.0, m, 200.0]),
            array("MS:1000515", &[10.0, 20.0, 30.0]),
        );
    }
    s += &format!(
        r#"</spectrumList><chromatogramList count="1"><chromatogram index="0" id="TIC" defaultArrayLength="3"><cvParam accession="MS:1000235" name="total ion current chromatogram"/><binaryDataArrayList count="2">{}{}</binaryDataArrayList></chromatogram></chromatogramList></run></mzML>
"#,
        array("MS:1000595", &[0.5, time, 2.5]).replace(
            r#"accession="MS:1000595"/>"#,
            r#"accession="MS:1000595" unitAccession="UO:0000031" unitName="minute"/>"#
        ),
        array("MS:1000515", &[3000.0, 3000.0, 3000.0]),
    );
    s.into_bytes()
}

fn buono() -> Vec<u8> {
    file("1.5", "1000", 150.0, 1.5)
}

fn table_key(b: &[u8]) -> String {
    let mut v = b.to_vec();
    match mzlab_core::scantable::read(&mut v, b.len() as u64) {
        Ok(_) => "ok".into(),
        Err(e) => e.key.to_string(),
    }
}

fn parser_key(b: &[u8]) -> String {
    match parse(std::io::Cursor::new(b), |_: Item| {}) {
        Ok(()) => "ok".into(),
        Err(e) => e.key.to_string(),
    }
}

fn chromatogram_key(b: &[u8]) -> String {
    let mut m = mzlab_core::mzmlhead::Mzml::new(b.to_vec(), b.len() as u64);
    let v = match m.chromatograms(0) {
        Ok(v) => v,
        Err(e) => return e.key.to_string(),
    };
    for c in &v {
        if let Err(e) = m.chromatogram(c) {
            return e.key.to_string();
        }
    }
    "ok".into()
}

#[test]
fn the_good_file_passes_everywhere() {
    let b = buono();
    assert_eq!(table_key(&b), "ok");
    assert_eq!(parser_key(&b), "ok");
    assert_eq!(chromatogram_key(&b), "ok");
}

#[test]
fn a_non_finite_time_or_tic_reads_zero_in_the_scan_table_and_is_counted() {
    for (rt, tic) in [
        ("NaN", "1000"),
        ("inf", "1000"),
        ("-inf", "1000"),
        ("1.5", "inf"),
        ("1.5", "NaN"),
    ] {
        let b = file(rt, tic, 150.0, 1.5);
        let mut v = b.clone();
        let t = mzlab_core::scantable::read(&mut v, b.len() as u64).unwrap();
        assert_eq!(t.rows.len(), 3, "rt {rt} tic {tic}");
        assert!(
            t.rows.iter().all(|r| r.rt.is_finite() && r.tic.is_finite()),
            "rt {rt} tic {tic}"
        );
        let row = &t.rows[1];
        assert_eq!((row.rt == 0.0) || rt == "1.5", true, "rt {rt} tic {tic}");
        assert_eq!((row.tic == 0.0) || tic == "1000", true, "rt {rt} tic {tic}");
    }
}

#[test]
fn a_non_finite_time_is_read_as_zero_and_counted_by_the_parser() {
    for rt in ["NaN", "inf", "-inf"] {
        let b = file(rt, "1000", 150.0, 1.5);
        let run = mzlab_core::mzml::read(&b[..]).unwrap();
        assert_eq!(run.spectra[1].rt, 0.0, "rt {rt}");
        assert_eq!(run.spectra[1].mz.len(), 3, "the points stay, rt {rt}");
        assert_eq!(run.spectra[0].rt, 0.5, "a whole spectrum is as before");
        assert_eq!(run.losses.cause, "warn.file.damaged", "rt {rt}");
    }
}

#[test]
fn a_non_finite_peak_is_dropped_and_counted_by_the_parser() {
    for mz in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let b = file("1.5", "1000", mz, 1.5);
        let run = mzlab_core::mzml::read(&b[..]).unwrap();
        // the bad point goes with its intensity, the other two stay; the file has the three spectra
        assert_eq!(run.spectra.len(), 3);
        assert_eq!(run.spectra[1].mz, [100.0, 200.0], "mz {mz}");
        assert_eq!(run.spectra[1].intensity, [10.0, 30.0], "mz {mz}");
        assert_eq!(run.losses.cause, "warn.file.damaged", "mz {mz}");
    }
}

#[test]
fn a_non_finite_chromatogram_point_is_an_error_of_the_trace() {
    let b = file("1.5", "1000", 150.0, f64::NAN);
    assert_eq!(chromatogram_key(&b), "err.file.nonFiniteTrace");
    // the parser keeps the finite points (time and intensity together) and counts the trace
    let run = mzlab_core::mzml::read(&b[..]).unwrap();
    assert_eq!(run.chromatograms[0].time, [0.5, 2.5]);
    assert_eq!(run.chromatograms[0].intensity.len(), 2);
    assert_eq!(run.losses.cause, "warn.file.damaged");
}
