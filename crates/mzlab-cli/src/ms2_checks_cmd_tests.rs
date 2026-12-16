use crate::execute;

fn run(a: &[&str]) -> crate::Outcome {
    execute(&a.iter().map(|s| s.to_string()).collect::<Vec<_>>())
}

#[test]
fn the_command_prints_the_engine_document_and_exits_are_pinned() {
    let d = std::env::temp_dir().join(format!("ms2checks-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let ms1 = d.join("m.txt");
    std::fs::write(&ms1, "# invented peaks\n300.2 900\n300.9\t100\n").unwrap();
    let s = ms1.to_str().unwrap();
    let o = run(&[
        "ms2",
        "checks",
        "300.2",
        "--ms1",
        s,
        "--window",
        "299.7,301.2",
        "--formula",
        "C10H13N2O",
        "--res",
        "lr",
    ]);
    assert_eq!(o.code, 0);
    let want = mzlab_feat::interp::querychk_route::route(
        r#"{"precursor":300.2,"window":[299.7,301.2],"ms1":[[300.2,900],[300.9,100]],"formulas":["C10H13N2O"],"hr":false}"#,
    )
    .unwrap();
    assert_eq!(String::from_utf8(o.stdout).unwrap(), format!("{want}\n"));
    assert_eq!(run(&["ms2", "checks", "--help"]).code, 0);
    for bad in [
        vec!["ms2", "checks"],
        vec!["ms2", "checks", "300.2"],
        vec!["ms2", "checks", "300.2", "--ms1", s, "--nope", "1"],
        vec!["ms2", "checks", "300.2", "--ms1", s, "--charge", "0"],
        vec!["ms2", "checks", "300.2", "--ms1", s, "--window", "5"],
        vec!["ms2", "checks", "-3", "--ms1", s],
    ] {
        assert_eq!(run(&bad).code, 2, "{bad:?}");
    }
    assert_eq!(
        run(&["ms2", "checks", "300.2", "--ms1", "/nonexistent/m.txt"]).code,
        4
    );
    std::fs::remove_dir_all(&d).ok();
}
