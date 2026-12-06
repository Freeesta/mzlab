//! `mzlab-cli llm context REQUEST.json`, the assistant's structure task of one feature: from a synthetic table and a row the task is the bytes of
//! `mzlab_feat::chem::proposal::task_json` on the card's docs (the function of the molkit `.wasm` and the app), the model's answer comes back as
//! `structure-proposals/1` with actor `agent` and no level, and the exit codes (2, 4, 5) are pinned. Synthetic data only.

use mzlab_core::json::{parse, Value};
use mzlab_feat::chem::proposal::{proposals_json, task_json};
use mzlab_feat::store::Slice;
use mzlab_ops::run::table::core;

use crate::execute;
use crate::tests::{mzml, page_table};

fn run(req: &std::path::Path) -> (u8, String, String) {
    let a = ["llm", "context", &req.to_string_lossy()].map(String::from);
    let o = execute(&a);
    (o.code, String::from_utf8(o.stdout).unwrap(), o.stderr)
}

#[test]
fn a_table_row_gives_the_task_and_an_answer_gives_the_agent_proposals() {
    let dir = std::env::temp_dir().join(format!("mzlab_cli_structure_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let files: Vec<(String, Vec<u8>)> = ["s_t0", "s_t10"]
        .iter()
        .zip([0.0, 10.0])
        .map(|(n, t)| (format!("{n}.mzML"), mzml(t)))
        .collect();
    let (table, inputs) = page_table(&files, "");
    let t = dir.join("t.mzfeat");
    std::fs::write(&t, &table).unwrap();
    let size = table.len() as u64;
    let list: Vec<String> = inputs
        .iter()
        .map(|(n, s)| format!(r#"{{"name":"{n}","sha256":"{s}"}}"#))
        .collect();
    let samples = core::samples_json(&format!(r#"{{"files":[{}]}}"#, list.join(","))).unwrap();
    let view = core::view_json(&mut Slice(&table), size, &samples, "").unwrap();
    let id = parse(view.as_bytes()).unwrap().get("rows").unwrap().arr()[0]
        .f64()
        .unwrap() as u32;
    let docs = core::card_docs(&mut Slice(&table), size, &samples, id, "t.mzfeat", "").unwrap();
    let want = task_json(&format!(r#"{{"docs":{docs},"parent":"c1ccccc1O"}}"#)).unwrap();

    let req = dir.join("req.json");
    let tp = t.to_string_lossy().replace('\\', "\\\\");
    std::fs::write(
        &req,
        format!(r#"{{"table":"{tp}","id":{id},"parent":"c1ccccc1O"}}"#),
    )
    .unwrap();
    let (code, out, err) = run(&req);
    assert_eq!((code, out.trim_end()), (0, want.as_str()), "{err}");
    assert!(
        !out.contains("s_t0") && !out.contains("t.mzfeat"),
        "no file name is sent"
    );

    // the docs given directly are the same task
    std::fs::write(&req, format!(r#"{{"docs":{docs},"parent":"c1ccccc1O"}}"#)).unwrap();
    assert_eq!(run(&req).1, out);

    let answer = r#"{"proposals":[{"smiles":"Oc1ccccc1O","name":"catechol","pros":["one more O than the parent"],"cons":[],"level":"3"}]}"#;
    let body = format!(r#"{{"task":{},"answer":{answer}}}"#, out.trim_end());
    std::fs::write(&req, &body).unwrap();
    let (code, got, err) = run(&req);
    assert_eq!(
        (code, got.trim_end()),
        (0, proposals_json(&body).unwrap().as_str()),
        "{err}"
    );
    let v = parse(got.as_bytes()).unwrap();
    assert_eq!(v.get("actor").and_then(Value::str), Some("agent"));
    assert!(!got.contains("\"level\""));

    // exit codes: 4 an answer without proposals or a missing file, 5 a row the table does not have, 2 a request without the row
    std::fs::write(
        &req,
        format!(
            r#"{{"task":{},"answer":{{"proposals":[]}}}}"#,
            out.trim_end()
        ),
    )
    .unwrap();
    assert_eq!(run(&req).0, 4);
    assert_eq!(run(&dir.join("none.json")).0, 4);
    std::fs::write(&req, format!(r#"{{"table":"{tp}","id":999999}}"#)).unwrap();
    assert_eq!(run(&req).0, 5);
    std::fs::write(&req, format!(r#"{{"table":"{tp}"}}"#)).unwrap();
    assert_eq!(run(&req).0, 2);
    let _ = std::fs::remove_dir_all(&dir);
}
