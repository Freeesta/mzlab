//! An mzML saved in UTF-16 or Latin-1 opens like its UTF-8 twin; an unknown encoding is refused with its name (docs/agenti/readers-open.md).
#![cfg(feature = "aperti")]

mod common;

use common::*;
use mzlab_core::readers::Limits;

fn utf16(text: &str, le: bool, bom: bool) -> Vec<u8> {
    let mut out = if bom {
        vec![if le { 0xFF } else { 0xFE }, if le { 0xFE } else { 0xFF }]
    } else {
        vec![]
    };
    for u in text.encode_utf16() {
        out.extend(if le { u.to_le_bytes() } else { u.to_be_bytes() });
    }
    out
}

fn open(name: &str, b: Vec<u8>) -> Result<Box<dyn mzlab_core::readers::Reader>, &'static str> {
    mzlab_lettori::open(file_set(name, b), &Limits::sito()).map_err(|e| e.key)
}

#[test]
fn utf16_and_latin1_files_read_like_the_utf8_twin() {
    let scan = scans();
    let base = mzml_di(&scan, Cod::Piano, None);
    let text = String::from_utf8(base.clone()).unwrap();
    let latin = text.replacen(
        "<?xml version=\"1.0\"",
        "<?xml version=\"1.0\" encoding=\"ISO-8859-1\"",
        1,
    );
    let latin = if latin == text {
        format!("<?xml version=\"1.0\" encoding=\"ISO-8859-1\"?>{text}")
    } else {
        latin
    };
    // one byte above ASCII, or the plain reader would take the file as it is
    let latin = latin.replacen("?>", "?><!-- caf\u{e9} -->", 1);
    let cases: Vec<(&str, Vec<u8>)> = vec![
        ("le.mzML", utf16(&text, true, true)),
        ("be.mzML", utf16(&text, false, true)),
        ("le_nobom.mzML", utf16(&text, true, false)),
        (
            "latin.mzML",
            latin.chars().map(|c| c as u32 as u8).collect(),
        ),
    ];
    for (name, bytes) in cases {
        let mut l = open(name, bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(l.samples()[0].scansioni, scan.len(), "{name}");
        for (k, x) in scan.iter().enumerate() {
            assert_eq!(l.scan(0, k).unwrap().mz, x.mz, "{name} scan {k}");
        }
    }
}

#[test]
fn an_unknown_encoding_is_refused_with_its_name() {
    let text = String::from_utf8(mzml_di(&scans(), Cod::Piano, None)).unwrap();
    let t = format!(
        "<?xml version=\"1.0\" encoding=\"Shift_JIS\"?>{}",
        text.trim_start_matches(|c| c != '<')
            .replacen("<?xml version=\"1.0\"?>", "", 1)
    );
    let e = mzlab_lettori::open(file_set("sj.mzML", t.into_bytes()), &Limits::sito())
        .err()
        .expect("refused");
    assert_eq!(e.key, "err.file.xml");
    assert!(format!("{e:?}").contains("shift_jis"), "{e:?}");
}
