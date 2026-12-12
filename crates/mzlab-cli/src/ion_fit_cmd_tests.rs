//! `ion fit`: the command prints the bytes of `isofit::fit_text` for the request it builds, the options reach the request, the warnings go to
//! stderr, and each kind of failure has its exit code (2 usage, 4 an unreadable spectrum).

use crate::execute;

/// `ion fit` with a spectrum that does not exist (`contract_tests` runs it under the missing-input contract: exit 4, one `error/1`).
pub(crate) const MISSING: &[&[&str]] = &[&[
    "ion",
    "fit",
    "/nonexistent/s.json",
    "--set",
    "formula=C2H6O,adduct=[M+H]+",
]];

fn run(a: &[&str]) -> crate::Outcome {
    execute(&a.iter().map(|s| s.to_string()).collect::<Vec<_>>())
}

/// A spectrum file of invented points, removed when dropped.
struct Spec(std::path::PathBuf);

impl Spec {
    fn new(tag: &str, text: &str) -> Self {
        let p = std::env::temp_dir().join(format!("ion_fit_{tag}_{}.json", std::process::id()));
        std::fs::write(&p, text).unwrap();
        Spec(p)
    }
    fn path(&self) -> &str {
        self.0.to_str().unwrap()
    }
}

impl Drop for Spec {
    fn drop(&mut self) {
        std::fs::remove_file(&self.0).ok();
    }
}

const POINTS: &str = "[[236.14,5000],[237.143,700],[238.146,60]]";

const ION: &str = "formula=C12H17N3O2,adduct=[M+H]+";
const WANT: &str = "{\"formula\":\"C12H17N3O2\",\"adduct\":\"[M+H]+\",\"mz\":[236.14,237.143,238.146],\"y\":[5000,700,60]}";

#[test]
fn the_command_prints_the_function_json_for_both_shapes_of_spectrum() {
    let a = Spec::new(
        "pts",
        &format!("{{\"schema\":\"spectrum/1\",\"n_points\":3,\"points\":{POINTS}}}"),
    );
    let b = Spec::new(
        "arr",
        "{\"mz\":[236.14,237.143,238.146],\"y\":[5000,700,60]}",
    );
    let want = mzlab_core::isofit::fit_text(WANT).unwrap();
    for s in [&a, &b] {
        let o = run(&["ion", "fit", s.path(), "--set", ION]);
        assert_eq!(o.code, 0, "{}", o.stderr);
        assert_eq!(String::from_utf8(o.stdout).unwrap(), format!("{want}\n"));
        assert!(
            o.stderr.starts_with("note: 3 of 3 sticks found"),
            "{}",
            o.stderr
        );
    }
    // a file that is a whole request needs no --set, and --set wins over the file
    let whole = Spec::new("req", &WANT.replace("[M+H]+", "[M+Na]+"));
    let na = run(&["ion", "fit", whole.path()]);
    assert_eq!(na.code, 0, "{}", na.stderr);
    assert!(String::from_utf8(na.stdout)
        .unwrap()
        .contains("\"adduct\":\"[M+Na]+\""));
    let h = run(&["ion", "fit", whole.path(), "--set", "adduct=[M+H]+"]);
    assert_eq!(String::from_utf8(h.stdout).unwrap(), format!("{want}\n"));
}

#[test]
fn the_options_reach_the_request_and_a_warning_goes_to_stderr() {
    let s = Spec::new("opt", &format!("{{\"points\":{POINTS}}}"));
    let o = run(&[
        "ion",
        "fit",
        s.path(),
        "--set",
        ION,
        "--set",
        "mode=hr,scale=mono,kind=centroid",
        "--set",
        "r200=60000,tol_ppm=0.01,min_rel=0.5",
    ]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let more = ",\"mode\":\"hr\",\"scale\":\"mono\",\"kind\":\"centroid\",\"r200\":60000,\"tol_ppm\":0.01,\"min_rel\":0.5}";
    let want = mzlab_core::isofit::fit_text(&WANT.replace('}', more)).unwrap();
    assert_eq!(String::from_utf8(o.stdout).unwrap(), format!("{want}\n"));
    // the invented points are rounded to a few decimals: nothing within 0.01 ppm, which is an answer with its warnings
    assert!(
        o.stderr.contains("warning: ") && o.stderr.contains("warn.iso.fit.noMono"),
        "{}",
        o.stderr
    );
}

#[test]
fn each_failure_has_its_exit_code() {
    let s = Spec::new("bad", &format!("{{\"points\":{POINTS}}}"));
    let junk = Spec::new("junk", "{\"points\":[[1]]}");
    let p = s.path();
    for a in [
        vec!["ion", "fit"],
        vec!["ion", "fit", p],
        vec!["ion", "fit", p, "--set", "formula=C12H17N3O2"],
        vec!["ion", "fit", p, "--set", "formula=C12H17N3O2,adduct=[M+Q]+"],
        vec!["ion", "fit", p, "--set", ION, "--set", "mode=low"],
        vec!["ion", "fit", p, "--set", ION, "--set", "nope=1"],
        vec!["ion", "fit", p, "--set", ION, "--set", "r200=5000"],
        vec!["ion", "fit", p, "--set", ION, "--nope"],
    ] {
        assert_eq!(run(&a).code, 2, "{a:?}");
    }
    // an ion that cannot be: the adduct takes away more atoms than the formula has
    assert_eq!(
        run(&["ion", "fit", p, "--set", "formula=H,adduct=[M-H-H2O]-"]).code,
        1
    );
    for a in [
        vec!["ion", "fit", "/no/such.json", "--set", ION],
        vec!["ion", "fit", junk.path(), "--set", ION],
    ] {
        assert_eq!(run(&a).code, 4, "{a:?}");
    }
    assert_eq!(run(&["ion", "fit", "--help"]).code, 0);
}

#[test]
fn format_csv_prints_the_table_of_the_function() {
    let f = Spec::new("csv", &format!("{{\"points\":{POINTS}}}"));
    let o = run(&[
        "ion",
        "fit",
        f.path(),
        "--set",
        "formula=C12H17N3O2,adduct=[M+H]+,format=csv,label=run 1",
    ]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let want = mzlab_core::isofit::fit_text(&format!(
        "{{\"points\":{POINTS},\"formula\":\"C12H17N3O2\",\"adduct\":\"[M+H]+\",\"format\":\"csv\",\"label\":\"run 1\"}}"
    ))
    .unwrap();
    assert_eq!(String::from_utf8(o.stdout).unwrap(), want);
    assert!(want.contains("\nspectrum,\"run 1\"\n"));
}

#[test]
fn a_data_file_gives_the_bytes_of_spectrum_get_then_ion_fit() {
    let (d, f) = crate::extract::tests::mzml_file("ion_fit_file");
    let got = run(&["spectrum", "get", &f, "--rt", "3"]);
    assert_eq!(got.code, 0, "{}", got.stderr);
    let s = d.join("s.json");
    std::fs::write(&s, &got.stdout).unwrap();
    let two = run(&["ion", "fit", s.to_str().unwrap(), "--set", ION]);
    let one = run(&["ion", "fit", &f, "--set", ION, "--set", "rt=3"]);
    assert_eq!(one.code, 0, "{}", one.stderr);
    assert_eq!(one.stdout, two.stdout);
    // a window is A-B (the comma separates the --set items)
    let w = run(&["spectrum", "get", &f, "--rt", "2,4"]);
    std::fs::write(&s, &w.stdout).unwrap();
    let two = run(&["ion", "fit", s.to_str().unwrap(), "--set", ION]);
    let one = run(&["ion", "fit", &f, "--set", ION, "--set", "rt=2-4"]);
    assert_eq!(one.stdout, two.stdout);
    // several times: a batch, one row per time and formula, named by the time
    let b = run(&[
        "ion",
        "fit",
        &f,
        "--set",
        "formula=C12H17N3O2;C2H6O,adduct=[M+H]+,rt=2;3,format=csv",
    ]);
    assert_eq!(b.code, 0, "{}", b.stderr);
    let t = String::from_utf8(b.stdout).unwrap();
    assert!(t.starts_with("spectrum,formula,"), "{t}");
    assert_eq!(
        t.lines().filter(|l| l.starts_with("\"rt ")).count(),
        4,
        "{t}"
    );
    // no rt nor scan is a usage error; a file that is not there keeps the exit code of `spectrum get`
    assert_eq!(run(&["ion", "fit", &f, "--set", ION]).code, 2);
    assert_eq!(
        run(&["ion", "fit", "/no/such.mzML", "--set", ION, "--set", "rt=3"]).code,
        4
    );
    std::fs::remove_dir_all(d).ok();
}

#[test]
fn xlsx_svg_and_a_batch_come_out_as_the_function_writes_them() {
    let f = Spec::new("fmt", &format!("{{\"points\":{POINTS}}}"));
    for (set, fmt) in [("format=xlsx", "xlsx"), ("format=svg,label=run 1", "svg")] {
        let o = run(&["ion", "fit", f.path(), "--set", ION, "--set", set]);
        assert_eq!(o.code, 0, "{}", o.stderr);
        let label = if fmt == "svg" {
            ",\"label\":\"run 1\""
        } else {
            ""
        };
        let want = mzlab_core::isofit_json::fit_bytes(
            &WANT.replace('}', &format!(",\"format\":\"{fmt}\"{label}}}")),
        )
        .unwrap();
        assert_eq!(o.stdout, want, "{fmt}");
    }
    let o = run(&[
        "ion",
        "fit",
        f.path(),
        "--set",
        "formula=C12H17N3O2;C12H15N3O2,adduct=[M+H]+",
    ]);
    let t = String::from_utf8(o.stdout).unwrap();
    assert!(
        t.starts_with("{\"schema\":\"iso-fit-batch/1\"") && t.ends_with("]}\n"),
        "{t}"
    );
    assert!(o.stderr.is_empty(), "{}", o.stderr);
}
