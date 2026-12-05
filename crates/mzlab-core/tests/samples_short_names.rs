//! Short ambiguous marks in synthetic names (`dk`, `dc`, a lone `d`, `bk`): listed with file, span and the role they could mean, never applied.

use mzlab_core::samples::{propose, short_tokens, short_tokens_json};

fn names(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

#[test]
fn short_marks_are_listed_with_their_span_and_change_no_role() {
    let set = names(&[
        "run/MQ_COND_dk_T30.mzML",
        "MQ_COND_DC_T00.mzML",
        "MQ_COND_D_T60.mzML",
        "X_bk_1.mzML",
        "MQ_H2O2_D_T30.mzML",
        "MQ_dark_dk_T10.mzML",
        "S_1d.mzML",
        "S_3 d.mzML",
        "S_3_d.mzML",
        "S_d1.mzML",
        "S_dkx_T10.d",
    ]);
    let got: Vec<_> = short_tokens(&set)
        .into_iter()
        .map(|t| (t.file, t.token, t.start, t.end, t.could_be, t.role))
        .collect();
    let row =
        |f: &str, t: &str, s, e, c, r: &str| (f.to_string(), t.to_string(), s, e, c, r.to_string());
    assert_eq!(
        got,
        [
            row("run/MQ_COND_dk_T30.mzML", "dk", 12, 14, "dark", "sample"),
            row("MQ_COND_DC_T00.mzML", "DC", 8, 10, "dark", "t0"),
            row("MQ_COND_D_T60.mzML", "D", 8, 9, "dark", "sample"),
            row("X_bk_1.mzML", "bk", 2, 4, "blank", "sample"),
            // `3_d` is not read as a time: the `d` could be a day or a dark mark, so it is shown
            row("S_3_d.mzML", "d", 4, 5, "dark", "sample"),
        ],
        "a lone d after a known condition, a dark file, a day read as a time (`1d`, `3 d`, `d1`), a longer word and an extension are not listed"
    );
    // the proposed roles are the ones without the rule
    let files: Vec<_> = set
        .iter()
        .map(|n| (n.clone(), String::new(), String::new()))
        .collect();
    let kinds: Vec<_> = propose(&files).into_iter().map(|s| s.kind).collect();
    assert_eq!(&kinds[..4], ["sample", "t0", "sample", "sample"]);
    assert_eq!(short_tokens_json(&[]), "[]");
    assert_eq!(
        short_tokens_json(&short_tokens(&names(&["A_dk.mzML"]))),
        r#"[{"file":"A_dk.mzML","token":"dk","start":2,"end":4,"could_be":"dark","role":"sample"}]"#
    );
}
