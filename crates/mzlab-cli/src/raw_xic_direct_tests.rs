//! `raw xic` on a vendor file with no cache reads the scans and builds no index; its document is the one the index gives (`--cache`), but for the
//! `command` it echoes. A question that needs the index still builds it.
#![allow(clippy::disallowed_methods)]

#[path = "../../mzlab-lettori/tests/common/thermo.rs"]
mod thermo;

use crate::execute;

fn run(args: &[&str]) -> (u8, String, String) {
    let o = execute(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>());
    (o.code, String::from_utf8(o.stdout).unwrap(), o.stderr)
}

/// The document without the `command` it echoes (the only member that names the flags).
fn body(doc: &str) -> String {
    let a = doc.find("\"command\":[").unwrap();
    let b = a + doc[a..].find(']').unwrap();
    format!("{}{}", &doc[..a], &doc[b..])
}

#[test]
fn the_scans_answer_what_the_index_answers() {
    let d = tempfile::tempdir().unwrap();
    let f = d.path().join("x.raw");
    std::fs::write(&f, thermo::Raw::tsq(63, 40).bytes()).unwrap();
    let f = f.to_str().unwrap();
    let cache = d.path().join("cache");
    let cache = cache.to_str().unwrap();
    let mut compared = 0;
    for extra in [
        vec![],
        vec!["--da", "0.02", "--mz-offset", "0.01"],
        vec!["--ms-level", "2"],
        vec!["--polarity", "+"],
        vec!["--polarity", "-", "--set", "min_sn=2"],
        vec!["--sample", "7"],
    ] {
        let mut args = vec![
            "raw",
            "xic",
            f,
            "--mz",
            "150.5,300,455.25",
            "--rt",
            "0.1,0.6",
        ];
        args.extend(extra.iter().copied());
        let (code, out, err) = run(&args);
        assert!(!err.contains("index built"), "{err}");
        args.extend(["--cache", cache]);
        let (code_i, out_i, err_i) = run(&args);
        assert_eq!(code, code_i, "{extra:?}: {err} / {err_i}");
        if code == 0 {
            assert_eq!(body(&out), body(&out_i), "{extra:?}");
            compared += 1;
        } else {
            assert_eq!(out, out_i);
            assert_eq!(err, err_i);
        }
    }
    assert!(compared >= 5, "{compared}");
    // the ion scale and a measured offset read the index: built as before, same exit
    for extra in [vec!["--ions"], vec!["--mz-offset", "auto:300"]] {
        let mut args = vec!["raw", "xic", f, "--mz", "300", "--rt", "0.1,0.6"];
        args.extend(extra.iter().copied());
        let (code, out, err) = run(&args);
        assert_eq!(code, 0, "{err}");
        assert!(out.starts_with("{\"schema\":\"raw-xic/1\""));
    }
}
