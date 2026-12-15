#![allow(clippy::unwrap_used, clippy::indexing_slicing)]
//! The mzML drafts before 1.0 store binary arrays big-endian: they read as the same values as their little-endian 1.1 twin.
use crate::mzml::read;
use base64::Engine;
use std::io::Write;

fn b64(raw: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(raw)
}

fn file(version: &str, zlib: bool, mz: &[u8], inten: &[u8]) -> String {
    let z = |raw: &[u8]| {
        if zlib {
            let mut e = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
            e.write_all(raw).unwrap();
            e.finish().unwrap()
        } else {
            raw.to_vec()
        }
    };
    let comp = if zlib {
        r#"<cvParam accession="MS:1000574"/>"#
    } else {
        ""
    };
    let a = |acc: &str, raw: &[u8]| {
        format!(
            r#"<binaryDataArray><cvParam accession="MS:1000523"/>{comp}<cvParam accession="{acc}"/><binary>{}</binary></binaryDataArray>"#,
            b64(&z(raw))
        )
    };
    format!(
        r#"<mzML version="{version}"><run><spectrumList count="1"><spectrum index="0" id="scan=1" defaultArrayLength="3"><binaryDataArrayList>{}{}</binaryDataArrayList></spectrum></spectrumList></run></mzML>"#,
        a("MS:1000514", mz),
        a("MS:1000515", inten)
    )
}

fn bytes(v: &[f64], big: bool) -> Vec<u8> {
    v.iter()
        .flat_map(|x| {
            if big {
                x.to_be_bytes()
            } else {
                x.to_le_bytes()
            }
        })
        .collect()
}

#[test]
fn draft_arrays_read_big_endian() {
    let (mz, it) = ([100.25, 200.5, 300.75], [10.0, 20.0, 30.0]);
    for zlib in [false, true] {
        for v in ["0.93", "0.99.0", "0.99.1", "0.99.8"] {
            let run = read(file(v, zlib, &bytes(&mz, true), &bytes(&it, true)).as_bytes()).unwrap();
            assert_eq!(run.spectra[0].mz, mz, "{v} zlib={zlib}");
            assert_eq!(run.spectra[0].intensity, [10.0f32, 20.0, 30.0]);
            assert!(!run.losses.partial());
        }
    }
}

#[test]
fn later_versions_stay_little_endian() {
    let (mz, it) = ([100.25, 200.5, 300.75], [10.0, 20.0, 30.0]);
    for v in ["0.99.9", "0.99.10", "1.0.0", "1.1.0"] {
        let run = read(file(v, false, &bytes(&mz, false), &bytes(&it, false)).as_bytes()).unwrap();
        assert_eq!(run.spectra[0].mz, mz, "{v}");
    }
}
