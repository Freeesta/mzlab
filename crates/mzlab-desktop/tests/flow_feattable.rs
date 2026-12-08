//! The feature table of a Flow run opens in the app (APP-FLOW-FEATSTATE): the `.mzfeat` the default plan (Import data, Build feature table) writes is read back
//! by the page (`flow/read`, base64), handed to the app with `feat/table` `hold`, and the views of the table answer as for a table built in mzFinder.
//! Before `hold` the same view is `error.featState`: the app had never held the table of a Flow run, so the Results showed that raw key instead of the table.
use std::path::Path;

use mzlab_desktop::rpc::Answer;
use mzlab_desktop::State;
use mzlab_feat::store::Slice;
use mzlab_ops::run::table::core::{samples_json, view_json};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

const PLAN: &str = r#"{"format":"mzflow/2","inputs":[{"name":"a.mzML","type":"raw"},{"name":"b.mzML","type":"raw"}],"steps":[
{"id":"idx","step":"index.mzidx@1","in":{"source":["file:a.mzML","file:b.mzML"]}},
{"id":"det","step":"features.detect@1","in":{"index":["idx.index"]}},
{"id":"ali","step":"features.align@1","in":{"peaks":["det.peaks"]}},
{"id":"gap","step":"features.gapfill@1","in":{"table":"ali.table","index":["idx.index"]}}]}"#;

fn text(a: Answer) -> String {
    match a {
        Answer::Text(t) => t,
        Answer::Bytes(_) => panic!("bytes"),
    }
}

#[test]
fn the_table_of_a_flow_run_opens_in_the_app() {
    let data = tempfile::tempdir().unwrap();
    let st = State::new();
    st.set_data_folder(data.path().join("app"));
    st.set_flow_folder(data.path().join("flow"));
    let ex = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../mzlab/web/esempi");
    for (name, src) in [
        ("a.mzML", "FullScan-10min.mzML"),
        ("b.mzML", "FullScan-30min.mzML"),
    ] {
        let to = data.path().join(name);
        std::fs::copy(ex.join(src), &to).unwrap();
        let (id, _) = st.pick(to).unwrap();
        st.rpc("lr_put", &json!({ "name": name, "fid": id }), &[])
            .unwrap();
    }
    let out: Value = serde_json::from_str(&text(
        st.rpc("flow/run", &json!({ "plan": PLAN }), &[]).unwrap(),
    ))
    .unwrap();
    let prov = out["prov"].as_str().unwrap();
    assert!(!prov.contains("\"error\""), "{prov}");
    let name = std::fs::read_dir(out["dir"].as_str().unwrap())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .find(|n| n.starts_with("gap") && n.ends_with(".mzfeat"))
        .expect("the gap-filled table");
    // what the page does: the bytes of the file, then the session of the table on them
    let read: Value = serde_json::from_str(&text(
        st.rpc(
            "flow/read",
            &json!({ "name": name, "encoding": "base64" }),
            &[],
        )
        .unwrap(),
    ))
    .unwrap();
    let b64 = read["base64"].as_str().unwrap();
    let bytes = std::fs::read(Path::new(out["dir"].as_str().unwrap()).join(&name)).unwrap();
    let sha: String = Sha256::digest(&bytes)
        .iter()
        .map(|x| format!("{x:02x}"))
        .collect();
    let samples =
        samples_json(r#"{"files":[{"name":"a.mzML","sha256":""},{"name":"b.mzML","sha256":""}]}"#)
            .unwrap();
    let view = || {
        st.rpc(
            "feat/table",
            &json!({"kind": "view", "samples": samples, "spec": "", "sha256": sha, "polarity": 1}),
            &[],
        )
    };
    assert_eq!(view().err().unwrap().key, "error.featState");
    let hold = |p: Value| text(st.rpc("feat/table", &p, &[]).unwrap());
    assert_eq!(
        hold(json!({"kind": "hold", "sha256": sha})),
        r#"{"held":false}"#
    );
    assert_eq!(
        hold(json!({"kind": "hold", "sha256": sha, "base64": b64})),
        r#"{"held":true}"#
    );
    let want = view_json(&mut Slice(&bytes), bytes.len() as u64, &samples, "").unwrap();
    assert!(want.contains("\"rows\""), "{want}");
    assert_eq!(text(view().unwrap()), want);
}
