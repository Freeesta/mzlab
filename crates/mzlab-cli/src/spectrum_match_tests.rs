//! `spectrum match`: a known compound found in a synthetic library from a file scan and from a spectrum document (the same bytes), a folder of libraries, and the usage errors.

use mzlab_core::json::{parse, Value};
use mzlab_lib::build::{build_in_memory, BuildOpts};
use mzlab_lib::spec::{Meta, Spectrum};

use super::compare_tests::mzml;
use crate::extract::tests::run;

const MZ: [f64; 6] = [60.0, 80.0, 100.0, 120.0, 150.0, 170.0];
const IT: [f64; 6] = [100.0, 400.0, 900.0, 300.0, 700.0, 200.0];

fn library(dir: &std::path::Path, file: &str, name: &str, key: &str) {
    let s = Spectrum {
        prec: 200.0,
        pol: 1,
        mz: MZ.to_vec(),
        it: IT.to_vec(),
        meta: Meta {
            name: name.into(),
            inchikey: key.into(),
            accession: format!("ACC-{name}"),
            adduct: "[M+H]+".into(),
            ..Meta::default()
        },
        rt: None,
        ri: None,
        ei: false,
    };
    std::fs::write(
        dir.join(file),
        build_in_memory(&[s], BuildOpts::default()).unwrap().0,
    )
    .unwrap();
}

/// A missing input is exit 4 (checked by `contract_tests`).
pub(crate) const MISSING: &[&[&str]] = &[&[
    "spectrum",
    "match",
    "/nonexistent/x.mzML",
    "--rt",
    "1",
    "--lib",
    "/nonexistent/lib.mzlib",
]];

const SET: &str = "tol=0.5,tol_unit=da,frag_da=0.5";

#[test]
fn a_scan_is_matched_to_its_compound_the_same_from_a_file_and_from_a_document() {
    let peaks: Vec<(f64, f32)> = MZ.iter().zip(IT).map(|(m, i)| (*m, i as f32)).collect();
    let (d, file) = mzml("match", "q.mzML", &[(1.0, 200.0, 25.0, peaks)]);
    library(&d, "alpha.mzlib", "Alpha", "AAAAAAAAAAAAAA-AAAAAAAAAA-N");
    library(&d, "beta.mzlib", "Beta", "BBBBBBBBBBBBBB-BBBBBBBBBB-N");
    let libs = d.to_string_lossy().into_owned();
    let o = run(&[
        "spectrum",
        "match",
        &file,
        "--rt",
        "1",
        "--lib",
        &libs,
        "--set",
        "tol=0.5",
        "--set",
        "tol_unit=da",
        "--set",
        "frag_da=0.5",
    ]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let v = parse(&o.stdout).unwrap();
    assert_eq!(v.get("schema").and_then(Value::str), Some("libmatch/1"));
    let c = v.get("compounds").unwrap().arr();
    assert!(
        !c.is_empty()
            && c[0]
                .get("name")
                .and_then(Value::str)
                .is_some_and(|n| n == "Alpha" || n == "Beta")
    );
    assert!(
        c[0].get("spectra").unwrap().arr()[0]
            .get("entropy")
            .and_then(Value::f64)
            .unwrap()
            > 0.99
    );
    assert_eq!(v.get("libraries").unwrap().arr().len(), 2);
    assert!(
        o.stderr.contains("compounds in 2 libraries"),
        "{}",
        o.stderr
    );
    // the spectrum as a document, one library: the same bytes as the scan gives for that library
    let doc = d.join("spec.json");
    std::fs::write(
        &doc,
        format!("{{\"mz\":{MZ:?},\"it\":{IT:?},\"prec\":200,\"polarity\":1}}"),
    )
    .unwrap();
    let a = d.join("alpha.mzlib").to_string_lossy().into_owned();
    let (x, y) = (
        run(&[
            "spectrum",
            "match",
            "--spectrum",
            &doc.to_string_lossy(),
            "--lib",
            &a,
            "--set",
            SET,
        ]),
        run(&[
            "spectrum", "match", &file, "--rt", "1", "--lib", &a, "--set", SET,
        ]),
    );
    assert_eq!((x.code, y.code), (0, 0), "{} {}", x.stderr, y.stderr);
    assert_eq!(x.stdout, y.stdout);
    let w = parse(&x.stdout).unwrap();
    assert_eq!(
        w.get("compounds").unwrap().arr()[0]
            .get("name")
            .and_then(Value::str),
        Some("Alpha")
    );
}

#[test]
fn usage_errors_are_refused() {
    let (d, file) = mzml(
        "matchbad",
        "q.mzML",
        &[(1.0, 200.0, 25.0, vec![(60.0, 1.0)])],
    );
    assert_eq!(run(&["spectrum", "match", &file, "--rt", "1"]).code, 2);
    let nolib = d.join("none.mzlib").to_string_lossy().into_owned();
    assert_ne!(
        run(&["spectrum", "match", &file, "--rt", "1", "--lib", &nolib]).code,
        0
    );
    let a = d.join("a.mzlib").to_string_lossy().into_owned();
    library(&d, "a.mzlib", "Alpha", "AAAAAAAAAAAAAA-AAAAAAAAAA-N");
    assert_eq!(
        run(&["spectrum", "match", &file, "--rt", "1", "--lib", &a, "--set", "top=x"]).code,
        2
    );
    assert_eq!(
        run(&["spectrum", "match", &file, "--rt", "1", "--lib", &a, "--set", "nope=1"]).code,
        2
    );
    assert!(run(&["spectrum", "match", "--help"])
        .stdout
        .starts_with(b"mzlab-cli spectrum match"));
}
