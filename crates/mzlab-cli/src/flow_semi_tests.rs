//! `quant.semi_estimate@1` in a plan: the files `flow run` writes are the text of the engine called by hand, the unit parameter reaches the rows and a second run reads the cache.

use std::path::PathBuf;

use mzlab_feat::flow_semi::{estimate, estimate_json};
use mzlab_feat::recipe::Recipe;
use mzlab_feat::store::{write_table, Origin};
use mzlab_feat::table::{Aligned, CELL_DETECTED};

const STDS: &str = "id,conc\n1,10\n2,10\n3,10\n4,10\n5,10\n";

fn table() -> Vec<u8> {
    let mut t = Aligned::with_capacity(1, 7);
    for k in 0..7 {
        let rt = 1.0 + k as f64;
        t.mz.push(200.0 + k as f64);
        t.rt.push(rt);
        t.area
            .push(10.0 * (10.0 + 0.2 * rt).exp() * (1.0 + 0.02 * (k % 3) as f64));
        t.height.push(1e5);
        t.apex_rt.push(rt as f32);
        t.width.push(0.1);
        t.state.push(CELL_DETECTED);
    }
    write_table(&t, &Recipe::default(), &Origin::default())
}

fn dir() -> PathBuf {
    let d = std::env::temp_dir().join(format!("mzlab_cli_semi_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("work")).unwrap();
    d
}

fn run(d: &std::path::Path) -> (String, String) {
    let plan = r#"{"format":"mzflow/2","inputs":[{"name":"t.mzfeat","type":"table"},{"name":"s.csv","type":"report"}],"steps":[{"id":"q","step":"quant.semi_estimate@1","in":{"table":"file:t.mzfeat","standards":"file:s.csv"},"params":{"unit":"ug/L"}}]}"#;
    let (run, prov) =
        crate::flow::run_plan_cached(plan.as_bytes(), d, &d.join("work"), 1, None, Some(false))
            .unwrap();
    assert!(
        run.skipped.is_empty() && !prov.contains("\"error\""),
        "{prov}"
    );
    let w = |n: &str| std::fs::read_to_string(d.join("work").join(n)).unwrap();
    (w("q.semi.csv"), w("q.semi.json"))
}

#[test]
fn the_plan_writes_the_files_of_the_engine_and_the_page_json_says_the_same() {
    let d = dir();
    let t = table();
    std::fs::write(d.join("t.mzfeat"), &t).unwrap();
    std::fs::write(d.join("s.csv"), STDS).unwrap();
    let by_hand = estimate(&t, STDS.as_bytes(), "{\"unit\":\"ug/L\"}").unwrap();
    let (csv, model) = run(&d);
    assert_eq!((&csv, &model), (&by_hand.csv, &by_hand.model));
    assert!(csv.lines().nth(6).unwrap().ends_with(",ug/L"));
    let page = mzlab_core::json::parse(
        estimate_json(&t, STDS.as_bytes(), "{\"unit\":\"ug/L\"}")
            .unwrap()
            .as_bytes(),
    )
    .unwrap();
    let get = |k: &str| page.get(k).and_then(|v| v.str()).unwrap().to_string();
    assert_eq!((csv.clone(), model.clone()), (get("csv"), get("model")));
    // a second run reads the cache and gives the same files
    assert_eq!(run(&d), (csv, model));
}
