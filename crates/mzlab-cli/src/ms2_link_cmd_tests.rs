//! `spectrum link`: decisions appended to a decisions file and written with `--out`, a bad one refused with its key and its exit code.

use super::run;

fn args(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| s.to_string()).collect()
}

#[test]
fn a_link_then_an_unlink_land_in_the_file() {
    let d = std::env::temp_dir().join(format!("mzlab_ms2_link_cmd_{}.json", std::process::id()));
    let _ = std::fs::remove_file(&d);
    let (p, next) = (d.to_str().unwrap(), d.with_extension("next.json"));
    let o = run(args(&[
        p,
        "--row",
        "3",
        "--file",
        "ms2.mzML",
        "--precursor",
        "400.4",
        "--ce",
        "15",
        "--note",
        "checked",
        "--out",
        p,
    ]));
    assert_eq!(o.code, 0, "{}", o.stderr);
    let o = run(args(&[
        p,
        "--row",
        "2",
        "--file",
        "ms2.mzML",
        "--precursor",
        "250.2",
        "--out",
        next.to_str().unwrap(),
    ]));
    assert_eq!(o.code, 0, "{}", o.stderr);
    let o = run(args(&[
        next.to_str().unwrap(),
        "--unlink",
        "--row",
        "1",
        "--file",
        "dda.mzML",
        "--precursor",
        "300.1235",
    ]));
    assert_eq!(o.code, 0, "{}", o.stderr);
    let text = String::from_utf8(o.stdout).unwrap();
    assert_eq!(
        text,
        "{\"schema\":\"ms2links/1\",\"decisions\":[{\"op\":\"link\",\"row\":3,\"file\":\"ms2.mzML\",\"precursor\":400.4,\"ce\":15,\"rt\":null,\"actor\":\"user\",\"note\":\"checked\"},{\"op\":\"link\",\"row\":2,\"file\":\"ms2.mzML\",\"precursor\":250.2,\"ce\":null,\"rt\":null,\"actor\":\"user\",\"note\":\"\"},{\"op\":\"unlink\",\"row\":1,\"file\":\"dda.mzML\",\"precursor\":300.1235,\"ce\":null,\"rt\":null,\"actor\":\"user\",\"note\":\"\"}]}\n"
    );
    let _ = (std::fs::remove_file(&d), std::fs::remove_file(&next));
}

#[test]
fn exit_codes_are_distinct() {
    let missing = std::env::temp_dir().join("mzlab_ms2_link_none.json");
    let p = missing.to_str().unwrap();
    // a decision the engine refuses is a usage error, with its key
    let o = run(args(&[p, "--row", "0", "--file", "a", "--precursor", "1"]));
    assert_eq!(o.code, 2);
    assert_eq!(o.error.unwrap().key, "err.ms2links.decision");
    assert_eq!(run(args(&[p, "--row", "x"])).code, 2);
    assert_eq!(run(args(&["--row", "1"])).code, 2);
    let dir = std::env::temp_dir();
    assert_eq!(
        run(args(&[
            dir.to_str().unwrap(),
            "--row",
            "1",
            "--file",
            "a",
            "--precursor",
            "1"
        ]))
        .code,
        4
    );
}
