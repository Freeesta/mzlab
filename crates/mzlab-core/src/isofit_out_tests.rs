//! Tests of the other answers of `isofit`: the `.xlsx` workbook holds the numbers of the CSV as numbers, the SVG figure the numbers of the
//! table, and a batch is the single comparisons row by row. Invented formulas and points.

use crate::isofit_json::{fit_bytes, fit_text};
use crate::json::parse;

const PTS: &str = "\"points\":[[236.14,5000],[237.143,700],[238.146,60],[240.1,300]]";
const ION: &str = "\"formula\":\"C12H17N3O2\",\"adduct\":\"[M+H]+\"";

fn req(more: &str) -> String {
    format!("{{{PTS},{ION}{more}}}")
}

#[test]
fn the_workbook_holds_the_rows_of_the_csv_as_numbers() {
    let csv = fit_text(&req(",\"format\":\"csv\",\"label\":\"a & b\"")).unwrap();
    let x = fit_bytes(&req(",\"format\":\"xlsx\",\"label\":\"a & b\"")).unwrap();
    assert!(x.starts_with(b"PK\x03\x04"));
    // stored parts: the sheet text is in the archive as it is
    let s = String::from_utf8_lossy(&x);
    let m = csv.lines().nth(1).unwrap();
    assert!(m.starts_with("M,236.13935,236.14,"), "{m}");
    assert!(
        s.contains("<c r=\"B2\"><v>236.13935</v></c><c r=\"C2\"><v>236.14</v></c>"),
        "{s}"
    );
    assert!(
        s.contains("<c r=\"A1\" s=\"1\" t=\"inlineStr\"><is><t xml:space=\"preserve\">stick</t>")
    );
    assert!(
        s.contains("<sheet name=\"Isotope comparison\"") && s.contains("<sheet name=\"Facts\"")
    );
    assert!(s.contains("a &amp; b") && s.contains(&crate::cite::text()));
    // the same bytes every time (fixed date in the archive)
    assert_eq!(
        x,
        fit_bytes(&req(",\"format\":\"xlsx\",\"label\":\"a & b\"")).unwrap()
    );
    // a workbook is not text: `fit_text` refuses it
    assert_eq!(
        fit_text(&req(",\"format\":\"xlsx\"")).unwrap_err().key,
        "err.iso.fit.value"
    );
}

#[test]
fn the_figure_shows_the_numbers_of_the_table() {
    let doc = parse(fit_text(&req("")).unwrap().as_bytes()).unwrap();
    let svg = fit_text(&req(",\"format\":\"svg\",\"label\":\"run 1\"")).unwrap();
    assert!(svg.starts_with("<svg ") && svg.ends_with("</svg>\n"));
    let score = doc
        .get("score")
        .unwrap()
        .get("value")
        .unwrap()
        .f64()
        .unwrap();
    let two = format!("{:.2}", score);
    assert!(
        svg.contains(&format!("Score {two} (3 of 3 sticks found)")),
        "{svg}"
    );
    // M+1: theoretical 14.358 %, observed 14.007 %: the overlay's rounding
    assert!(svg.contains("M+1 14% · 14% · Δ\u{2212}0.4"), "{svg}");
    assert!(svg.contains("Spectrum: run 1") && svg.contains("C12H17N3O2 [M+H]+"));
    // three hollow sticks, the measured sticks as lines
    assert_eq!(
        svg.matches("fill=\"none\" stroke=\"#0072B2\"").count(),
        4,
        "three sticks and the key"
    );
}

#[test]
fn a_batch_is_the_single_comparisons_row_by_row() {
    let b = format!(
        "{{\"adduct\":\"[M+H]+\",\"formula\":\"C12H17N3O2; C12H15N3O2\",\"spectra\":[{{\"label\":\"one\",{PTS}}},{{\"label\":\"two\",\"mz\":[236.14],\"y\":[10]}}]}}"
    );
    let v = parse(fit_text(&b).unwrap().as_bytes()).unwrap();
    assert_eq!(v.get("schema").unwrap().str(), Some("iso-fit-batch/1"));
    let rows = v.get("rows").unwrap().arr();
    assert_eq!(rows.len(), 4);
    let single = parse(fit_text(&req("")).unwrap().as_bytes()).unwrap();
    let r0 = &rows[0];
    assert_eq!(r0.get("spectrum").unwrap().str(), Some("one"));
    assert_eq!(r0.get("formula").unwrap().str(), Some("C12H17N3O2"));
    assert_eq!(
        r0.get("score").unwrap().f64(),
        single.get("score").unwrap().get("value").unwrap().f64()
    );
    assert_eq!(
        r0.get("d_mz_da").unwrap().f64(),
        single.get("sticks").unwrap().arr()[0]
            .get("d_mz_da")
            .unwrap()
            .f64()
    );
    assert_eq!(rows[3].get("spectrum").unwrap().str(), Some("two"));
    let csv = fit_text(&b.replace("{\"adduct\"", "{\"format\":\"csv\",\"adduct\"")).unwrap();
    assert_eq!(
        csv.lines().take_while(|l| !l.is_empty()).count(),
        5,
        "{csv}"
    );
    assert!(csv.contains("\nrows,4\n"));
    // one figure is one comparison
    let svg = b.replace("{\"adduct\"", "{\"format\":\"svg\",\"adduct\"");
    assert_eq!(fit_text(&svg).unwrap_err().key, "err.iso.fit.value");
    // a spectrum of the list with a member it does not know
    let bad = b.replace("\"label\":\"two\"", "\"label\":\"two\",\"rt\":3");
    assert_eq!(fit_text(&bad).unwrap_err().key, "err.iso.fit.param");
}
