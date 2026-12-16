use mzlab_core::json::parse;

use crate::extract::tests::{dir, run};

// Invented compounds, not from any real library.
const A: &str = "BEGIN IONS\nTITLE=a1\nPEPMASS=200.1000\nNAME=Fictacin B\nADDUCT=[M+H]+\nFORMULA=C10H12N2O\nINCHIKEY=AAAAAAAAAAAAAA-BBBBBBBBBB-N\nIONMODE=Positive\nACCESSION=A-1\n50.0 10\n100.0 100\nEND IONS\n";
const B: &str = "BEGIN IONS\nTITLE=b1\nPEPMASS=200.1001\nNAME=fictacin b\nADDUCT=[M+H]+\nFORMULA=C10H12N2O\nINCHIKEY=AAAAAAAAAAAAAA-ZZZZZZZZZZ-N\nIONMODE=Positive\nACCESSION=B-1\n50.0 20\n100.0 90\nEND IONS\n";

fn libs(name: &str) -> (std::path::PathBuf, String, String) {
    let d = dir(name);
    let (a, b) = (d.join("a.mgf"), d.join("b.mgf"));
    std::fs::write(&a, A).unwrap();
    std::fs::write(&b, B).unwrap();
    let s = |p: &std::path::Path| p.to_string_lossy().into_owned();
    (d.clone(), s(&a), s(&b))
}

#[test]
fn finds_in_both_libraries_and_the_answer_is_the_engine_text() {
    let (d, a, b) = libs("libfind_both");
    let o = run(&["lib", "find", "fictacin", &a, &b, "--json"]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let text = String::from_utf8(o.stdout).unwrap();
    let v = parse(text.trim().as_bytes()).unwrap();
    assert_eq!(v.get("schema").unwrap().str(), Some("lib-find/1"));
    assert_eq!(v.get("hits").unwrap().arr().len(), 2);
    assert_eq!(v.get("duplicates").unwrap().arr().len(), 1);
    // the engine called directly gives the same bytes (the site and the app call it too)
    let params =
        mzlab_lib::flowmatch::params_of_json(r#"{"value":"fictacin","by":"auto","exact":false}"#)
            .unwrap();
    let direct =
        mzlab_lib::find::find_text(&params, &[(&a, A.as_bytes()), (&b, B.as_bytes())]).unwrap();
    assert_eq!(text.trim_end(), direct);
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn a_missing_library_is_exit_4_and_a_missing_value_is_usage() {
    let (d, a, _) = libs("libfind_missing");
    assert_eq!(run(&["lib", "find", "x", &format!("{a}.no")]).code, 4);
    assert_eq!(run(&["lib", "find", "x"]).code, 2);
    let _ = std::fs::remove_dir_all(d);
}
