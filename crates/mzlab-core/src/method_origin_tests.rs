use super::*;

#[test]
fn a_path_is_joined_and_cut_to_its_name() {
    assert_eq!(
        join_path("D:\\Lab\\Study_A", "sample_01.raw").unwrap(),
        "D:\\Lab\\Study_A\\sample_01.raw"
    );
    assert_eq!(join_path("D:\\Lab\\", "a.raw").unwrap(), "D:\\Lab\\a.raw");
    assert_eq!(join_path("", "a.raw").unwrap(), "a.raw");
    assert_eq!(
        join_path("D:\\Lab", "E:\\Other\\a.raw").unwrap(),
        "E:\\Other\\a.raw"
    );
    assert!(join_path("", " ").is_none());
    assert_eq!(base_name("D:\\Lab\\a.raw"), "a.raw");
    assert_eq!(base_name("/data/x.d/"), "");
}

#[test]
fn the_path_of_a_wiff_is_found_in_a_text() {
    let t = "saved as D:\\Analyst Data\\Projects\\Example\\run_01.wiff by the driver";
    assert_eq!(
        path_ending(t, ".wiff").unwrap(),
        "D:\\Analyst Data\\Projects\\Example\\run_01.wiff"
    );
    assert!(path_ending("run_01.wiff", ".wiff").is_none());
    assert!(path_ending("no path here", ".wiff").is_none());
}

#[test]
fn paths_in_a_text_are_cut_to_the_file_name() {
    assert_eq!(
        redact_paths("run at D:\\Lab\\Study\\a.d, then \\\\PC-EXAMPLE\\share\\b.raw."),
        "run at a.d, then b.raw."
    );
    assert_eq!(redact_paths("no path, ratio 3:1"), "no path, ratio 3:1");
}

#[test]
fn the_scrub_keeps_the_name_and_drops_the_identity() {
    let doc = r#"{"schema":"method/1","origin":{"format":"thermo-raw","source_path":"D:\\Lab\\Study_A\\s1.raw","acquired":"2026-01-02T03:04:05"},"sample":{"method_file":"C:\\Methods\\m.meth","id":"s1"},"operator":{"user":"someone","computer":"PC-EXAMPLE"},"fields":[{"key":"Path","value":"D:\\Lab","identity":true},{"key":"Other","value":"E:\\x\\y"},{"key":"Keep","value":"1"}],"raw":[{"text":"in D:\\Lab\\a.d now"}]}"#;
    let out = scrub(doc);
    for gone in [
        "Study_A",
        "PC-EXAMPLE",
        "someone",
        "C:\\\\Methods",
        "D:\\\\Lab",
        "E:\\\\x",
    ] {
        assert!(!out.contains(gone), "{gone} in {out}");
    }
    for kept in [
        "\"source_path\":\"s1.raw\"",
        "\"method_file\":\"m.meth\"",
        "\"acquired\":\"2026-01-02T03:04:05\"",
        "\"Keep\"",
        "in a.d now",
    ] {
        assert!(out.contains(kept), "{kept} not in {out}");
    }
    assert_eq!(scrub("not json"), "not json");
}
