//! `quant semi` on an invented table: 6 standards on a known line against the retention time and 2 unknown features.

use super::run;
use mzlab_feat::recipe::Recipe;
use mzlab_feat::store::{write_table, Origin};
use mzlab_feat::table::{Aligned, CELL_DETECTED};

fn files(tag: &str) -> (String, String) {
    let dir = std::env::temp_dir().join(format!("mzlab_semi_{tag}_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut t = Aligned::with_capacity(1, 8);
    for k in 0..8 {
        let rt = 1.0 + k as f64;
        let conc = if k < 6 { 10.0 } else { 50.0 };
        t.mz.push(200.0 + k as f64);
        t.rt.push(rt);
        t.area.push(conc * (10.0 + 0.2 * rt).exp());
        t.height.push(1e5);
        t.apex_rt.push(rt as f32);
        t.width.push(0.1);
        t.state.push(CELL_DETECTED);
    }
    let (tp, sp) = (dir.join("t.mzfeat"), dir.join("s.csv"));
    std::fs::write(&tp, write_table(&t, &Recipe::default(), &Origin::default())).unwrap();
    std::fs::write(&sp, "id,conc\n1,10\n2,10\n3,10\n4,10\n5,10\n6,10\n").unwrap();
    (tp.display().to_string(), sp.display().to_string())
}

fn go(t: &str, s: &str, extra: &[&str]) -> crate::Outcome {
    let mut a = vec![t.to_string(), "--standards".to_string(), s.to_string()];
    a.extend(extra.iter().map(|x| x.to_string()));
    run(a)
}

#[test]
fn the_csv_the_model_and_the_json_agree() {
    let (t, s) = files("ok");
    let csv = go(&t, &s, &["--unit", "ug/L"]);
    assert_eq!(csv.code, 0);
    let csv = String::from_utf8(csv.stdout).unwrap();
    assert_eq!(csv.lines().count(), 9);
    assert!(csv
        .lines()
        .nth(7)
        .unwrap()
        .contains(",rt-line,outside,ug/L"));
    let dry = String::from_utf8(go(&t, &s, &["--dry-run"]).stdout).unwrap();
    assert!(dry.starts_with("{\"schema\":\"semiquant/1\""));
    let j = String::from_utf8(go(&t, &s, &["--json"]).stdout).unwrap();
    assert!(j.starts_with("{\"schema\":\"semiquant-run/1\",\"model\":{\"schema\":\"semiquant/1\""));
    assert!(j.contains("\"citation\":"));
}

#[test]
fn a_missing_file_a_bad_standard_file_and_a_bad_unit_have_their_own_codes() {
    let (t, s) = files("err");
    assert_eq!(go("/no/t.mzfeat", &s, &[]).code, 4);
    assert_eq!(go(&t, "/no/s.csv", &[]).code, 4);
    assert_eq!(go(&t, &t, &[]).code, 3);
    assert_eq!(go(&t, &s, &["--unit", "a,b"]).code, 2);
    assert_eq!(run(vec![t]).code, 2);
}
