//! A scan of an mzML with no `MS:1000285` (total ion current) is listed with the sum of its points, the value the TIC trace already
//! uses, not with 0; a scan that states its own total keeps it. Synthetic file written here, no lab data.

use mzlab_core::idxread::Index;
use mzlab_core::mzidx::build_mzml_to_vec;
use mzlab_core::routes::{Query, Routes};
use mzlab_core::upload::prepare;
use serde_json::Value;

fn b64(v: &[f64]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let b: Vec<u8> = v.iter().flat_map(|x| x.to_le_bytes()).collect();
    let mut s = String::new();
    for c in b.chunks(3) {
        let n = (u32::from(c[0]) << 16)
            | (u32::from(*c.get(1).unwrap_or(&0)) << 8)
            | u32::from(*c.get(2).unwrap_or(&0));
        for k in 0..4 {
            if k <= c.len() {
                s.push(T[((n >> (18 - 6 * k)) & 63) as usize] as char);
            } else {
                s.push('=');
            }
        }
    }
    s
}

fn spectrum(i: usize, tic: Option<f64>, mz: &[f64], it: &[f64]) -> String {
    let t = tic.map_or(String::new(), |v| {
        format!(
            r#"<cvParam cvRef="MS" accession="MS:1000285" name="total ion current" value="{v}"/>"#
        )
    });
    let arr = |acc: &str, nm: &str, v: &[f64]| {
        format!(
            r#"<binaryDataArray encodedLength="0"><cvParam cvRef="MS" accession="MS:1000523" name="64-bit float"/><cvParam cvRef="MS" accession="MS:1000576" name="no compression"/><cvParam cvRef="MS" accession="{acc}" name="{nm}"/><binary>{}</binary></binaryDataArray>"#,
            b64(v)
        )
    };
    format!(
        r#"<spectrum index="{i}" id="scan={}" defaultArrayLength="{}"><cvParam cvRef="MS" accession="MS:1000511" name="ms level" value="1"/><cvParam cvRef="MS" accession="MS:1000127" name="centroid spectrum"/><cvParam cvRef="MS" accession="MS:1000130" name="positive scan"/>{t}<scanList count="1"><scan><cvParam cvRef="MS" accession="MS:1000016" name="scan start time" value="{}" unitCvRef="UO" unitAccession="UO:0000031" unitName="minute"/></scan></scanList><binaryDataArrayList count="2">{}{}</binaryDataArrayList></spectrum>"#,
        i + 1,
        mz.len(),
        0.5 * (i + 1) as f64,
        arr("MS:1000514", "m/z array", mz),
        arr("MS:1000515", "intensity array", it)
    )
}

#[test]
fn the_scan_list_sums_the_points_when_the_header_has_no_total() {
    let body = [
        spectrum(0, None, &[100.0, 200.0, 300.0], &[10.0, 2000.5, 30.25]),
        spectrum(1, Some(777.0), &[100.0, 200.0], &[1.0, 2.0]),
        spectrum(2, None, &[150.0], &[7.0]),
    ]
    .concat();
    let xml = format!(
        r#"<?xml version="1.0" encoding="utf-8"?><mzML xmlns="http://psi.hupo.org/ms/mzml" version="1.1.0"><cvList count="1"><cv id="MS" fullName="x" version="1" URI="x"/></cvList><run id="r"><spectrumList count="3">{body}</spectrumList></run></mzML>"#
    );
    let mut src = xml.clone().into_bytes();
    let p = prepare(&mut src, xml.len() as u64, "t.mzML").unwrap();
    let (idx, _) = build_mzml_to_vec(&p.table, xml.as_bytes(), 64 << 20).unwrap();
    let len = idx.len() as u64;
    let mut r = Routes::new(Index::open(idx, len).unwrap());
    let text = r
        .handle("/api/scanlist", &Query::parse("k=0&level=1"))
        .unwrap()
        .unwrap();
    let v: Value = serde_json::from_str(&text).unwrap();
    let tic: Vec<f64> = v["tic"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_f64().unwrap())
        .collect();
    assert_eq!(tic, [2040.75, 777.0, 7.0], "{v}");
}
