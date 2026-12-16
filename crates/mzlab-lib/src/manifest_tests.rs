use super::*;
use crate::find::Catalog;

// Invented libraries, not from any real source.
const A: &str = "BEGIN IONS\nTITLE=a1\nPEPMASS=200.1000\nNAME=Fictacin B\nADDUCT=[M+H]+\nFORMULA=C10H12N2O\nINCHIKEY=AAAAAAAAAAAAAA-BBBBBBBBBB-N\nIONMODE=Positive\nACCESSION=A-1\nLICENSE=CC0\n50.0 10\n100.0 100\nEND IONS\n";
const B: &str = "BEGIN IONS\nTITLE=b1\nPEPMASS=310.2000\nNAME=Other\nADDUCT=[M+H]+\nFORMULA=C12H8O\nINCHIKEY=CCCCCCCCCCCCCC-DDDDDDDDDD-N\nIONMODE=Positive\nACCESSION=B-1\nLICENSE=CC-BY\n60.0 10\n120.0 100\nEND IONS\n";

fn cats(files: &[(&str, &str)]) -> Vec<Catalog> {
    files
        .iter()
        .map(|(n, t)| Catalog::from_named((n, t.as_bytes())).unwrap())
        .collect()
}

#[test]
fn the_list_has_the_content_fingerprint_and_the_licences() {
    let doc = manifest_text(&cats(&[("a.mgf", A), ("b.mgf", B)]), None).unwrap();
    let v = parse(doc.as_bytes()).unwrap();
    let libs = v.get("libraries").unwrap().arr();
    assert_eq!(libs.len(), 2);
    assert_eq!(libs[0].get("spectra").unwrap().f64(), Some(1.0));
    assert_eq!(libs[0].get("fingerprint").unwrap().str().unwrap().len(), 64);
    assert_ne!(libs[0].get("fingerprint"), libs[1].get("fingerprint"));
    assert!(v.get("diff").is_none());
}

#[test]
fn the_comparison_names_what_differs() {
    let there = manifest_text(&cats(&[("x/a.mgf", A)]), None).unwrap();
    // the same content under another path is the same library; a second library is only here
    let r = manifest_text(&cats(&[("a.mgf", A), ("b.mgf", B)]), Some(&there)).unwrap();
    let d = parse(r.as_bytes()).unwrap();
    let d = d.get("diff").unwrap();
    assert_eq!(d.get("same").unwrap().f64(), Some(1.0));
    assert_eq!(d.get("only_here").unwrap().arr().len(), 1);
    assert!(d.get("only_there").unwrap().arr().is_empty());
}

#[test]
fn a_document_that_is_not_a_list_is_refused_with_a_key() {
    let e = manifest_json(&cats(&[("a.mgf", A)]), "{\"schema\":\"other/1\"}").unwrap_err();
    assert!(e.contains("err.lib.manifest.format"), "{e}");
    assert!(manifest_json(&cats(&[("a.mgf", A)]), "").is_ok());
}

#[test]
fn an_mzlib_gives_its_own_info() {
    use crate::build::{BuildOpts, Builder};
    let spectra = crate::flowmatch::read_spectra(("a.mgf", A.as_bytes())).unwrap();
    let mut b = Builder::new(Vec::<u8>::new(), BuildOpts::default());
    b.set_source("Invented source", "1.2", "");
    for s in &spectra {
        b.add(s).unwrap();
    }
    let mut bytes = Vec::new();
    b.finish(&mut bytes).unwrap();
    let c = Catalog::from_named(("a.mzlib", &bytes)).unwrap();
    assert_eq!(
        (c.item.source.as_str(), c.item.version.as_str()),
        ("Invented source", "1.2")
    );
}
