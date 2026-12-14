//! `quant carryover` on the synthetic sequence of `tests/data/carryover/`: the bytes of the route, the plan, the flag and the exit codes.

use super::run;

const DATA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/data/carryover/");

fn go(extra: &[&str]) -> crate::Outcome {
    let mut a = vec![
        format!("{DATA}areas.csv"),
        "--samples".to_string(),
        format!("{DATA}samples.json"),
    ];
    a.extend(extra.iter().map(|s| s.to_string()));
    run(a)
}

#[test]
fn the_json_is_the_route_answer_with_the_citation() {
    let o = go(&["--json"]);
    assert_eq!(o.code, 0);
    let out = String::from_utf8(o.stdout).unwrap();
    let want = std::fs::read_to_string(format!("{DATA}carryover.json"))
        .unwrap()
        .replace("\r\n", "\n"); // a Windows checkout writes CRLF
    let cut = out.find(",\"citation\":").unwrap();
    assert_eq!(format!("{}}}\n", &out[..cut]), want);
}

#[test]
fn the_csv_has_one_row_per_ion_and_blank_and_the_flag_only_when_asked() {
    let plain = String::from_utf8(go(&[]).stdout).unwrap();
    assert_eq!(plain.lines().count(), 7);
    assert!(plain.lines().nth(1).unwrap().ends_with(",1.5,measured,"));
    let flagged = String::from_utf8(go(&["--set", "threshold_pct=1"]).stdout).unwrap();
    assert!(flagged
        .lines()
        .nth(1)
        .unwrap()
        .ends_with(",1.5,measured,true"));
}

#[test]
fn the_dry_run_lists_the_pairs_without_areas() {
    let o = go(&["--dry-run"]);
    let s = String::from_utf8(o.stdout).unwrap();
    assert!(s.starts_with("{\"schema\":\"carryover-plan/1\""));
    assert!(s.contains("{\"blank\":\"W1.mzML\",\"position\":1,\"previous\":\"S2.mzML\"}"));
    assert!(!s.contains("area"));
}

#[test]
fn exit_codes_tell_usage_bad_input_and_missing_file_apart() {
    assert_eq!(go(&["--set", "threshold_pct=2000"]).code, 2);
    assert_eq!(go(&["--set", "other=1"]).code, 2);
    assert_eq!(
        run(vec![
            format!("{DATA}areas.csv"),
            "--samples".into(),
            format!("{DATA}areas.csv")
        ])
        .code,
        3
    );
    assert_eq!(
        run(vec![
            format!("{DATA}areas.csv"),
            "--samples".into(),
            "/no/s.json".into()
        ])
        .code,
        4
    );
}

#[test]
fn dry_run_pairs_injections_even_when_their_areas_are_invalid() {
    let dir = crate::convert_fixtures::folder("carryover_dry_run");
    let path = dir.join("areas.csv");
    std::fs::write(&path, "file,id,area\nS1,x,invalid\nB1,x,5\n").unwrap();
    let mut args = vec![
        path.to_string_lossy().into_owned(),
        "--samples".into(),
        format!("{DATA}samples.json"),
    ];
    assert_eq!(run(args.clone()).code, 3);
    args.push("--dry-run".into());
    let o = run(args);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let text = String::from_utf8(o.stdout).unwrap();
    assert!(text.contains(r#""ids":["x"]"#));
    assert!(text.contains(r#""blank":"B1.mzML","position":1,"previous":"S1.mzML""#));
    let _ = std::fs::remove_dir_all(dir);
}
