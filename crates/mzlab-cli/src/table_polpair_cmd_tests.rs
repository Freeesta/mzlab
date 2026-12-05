//! `mzlab-cli table polpair` through `execute`: the bytes of the engine golden (`mzlab-feat/tests/data/polpair`), the parameters as `--set`, the
//! evidence on stderr, and one exit code per kind of failure.

use std::path::{Path, PathBuf};

fn data(n: &str) -> String {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../mzlab-feat/tests/data/polpair")
        .join(n)
        .to_string_lossy()
        .into_owned()
}

fn go(extra: &[&str]) -> crate::Outcome {
    let mut a: Vec<String> = vec!["table".into(), "polpair".into()];
    a.extend(extra.iter().map(|s| s.to_string()));
    crate::execute(&a)
}

fn tables() -> [String; 2] {
    [data("pos.mzfeat"), data("neg.mzfeat")]
}

#[test]
fn the_defaults_print_the_golden_bytes_and_stderr_says_the_rule() {
    let [p, n] = tables();
    let o = go(&[&p, &n, "--json"]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let want = std::fs::read_to_string(data("polpair.json")).unwrap() + "\n";
    assert_eq!(String::from_utf8(o.stdout).unwrap(), want);
    assert!(
        o.stderr
            .contains("5 positive and 4 negative rows -> 2 pairs"),
        "{}",
        o.stderr
    );
    assert!(
        o.stderr.contains("5 ppm") && o.stderr.contains("0.15 min"),
        "{}",
        o.stderr
    );
    // --json is accepted, the answer is the same without it
    let plain = go(&[&p, &n]);
    assert_eq!(plain.stdout, want.as_bytes());
}

#[test]
fn set_values_reach_the_engine() {
    let [p, n] = tables();
    let call = |params: &str| {
        let doc = mzlab_feat::polpair::cross_polarity(
            &mut std::fs::read(&p).unwrap(),
            std::fs::metadata(&p).unwrap().len(),
            &mut std::fs::read(&n).unwrap(),
            std::fs::metadata(&n).unwrap().len(),
            params,
        )
        .unwrap();
        doc + "\n"
    };
    let o = go(&[&p, &n, "--set", "trend=off", "--set", "rt_tol=1.5"]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let got = String::from_utf8(o.stdout).unwrap();
    assert_eq!(got, call(r#"{"trend":false,"rt_tol":1.5}"#));
    assert_eq!(got.matches("\"row_pos\"").count(), 4, "{got}");
    let o = go(&[&p, &n, "--set", "ppm=0.5"]);
    assert_eq!(String::from_utf8(o.stdout).unwrap(), call(r#"{"ppm":0.5}"#));
}

#[test]
fn each_failure_has_its_exit_code() {
    let [p, n] = tables();
    // 1: tables of other files (the positive table against itself is fine, so pair it with a table of other files)
    let d: PathBuf = std::env::temp_dir().join(format!("mzlab_cli_polpair_{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let mut other = std::fs::read(&n).unwrap();
    let at = other.windows(7).position(|w| w == b"s5.mzML").unwrap();
    other[at..at + 7].copy_from_slice(b"s9.mzML");
    let o_path = d.join("other.mzfeat");
    std::fs::write(&o_path, &other).unwrap();
    let o = go(&[&p, &o_path.to_string_lossy()]);
    assert_eq!(o.code, 1, "{}", o.stderr);
    assert_eq!(o.error.as_ref().unwrap().key, "error.polpair.files");
    // 2: usage
    for a in [
        &[p.as_str()][..],
        &[&p, &n, "--set", "ppm=-1"],
        &[&p, &n, "--set", "trend=maybe"],
        &[&p, &n, "--set", "min_common=1"],
        &[&p, &n, "--set", "nope=1"],
        &[&p, &n, "--bogus"],
    ] {
        assert_eq!(go(a).code, 2, "{a:?}");
    }
    let txt = d.join("t.mzfeat");
    std::fs::write(&txt, "not a table").unwrap();
    assert_eq!(go(&[&p, &txt.to_string_lossy()]).code, 2);
    // 4: missing
    assert_eq!(go(&[&p, "/no/such.mzfeat"]).code, 4);
    // 6: --out cannot be written
    assert_eq!(go(&[&p, &n, "--out", "/no/such/dir/x.json"]).code, 6);
    let _ = std::fs::remove_dir_all(&d);
}
