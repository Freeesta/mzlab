//! `feat/table` `hold`: a table the app did not build (the `.mzfeat` of a Flow run, which the Flow's Results open in the feature table view) is answered by
//! the `feat/table` calls that name its SHA-256 with the bytes of the step's table; before it the same call is `error.featState` (the raw key the app showed after the Flow).

use mzlab_feat::recipe::Recipe;
use mzlab_feat::samples::{self, propose};
use mzlab_feat::store::{write_table, Origin, Slice};
use mzlab_feat::table::{Aligned, CELL_DETECTED};
use mzlab_ops::run::table::core::view_json;
use serde_json::{json, Value};

use super::HELD;
use crate::engine::State;
use crate::feat::sha_hex;
use crate::flow_run::to_base64;
use crate::rpc::Answer;

/// A small table of `rows` rows over two files; `shift` makes another table.
fn table(rows: usize, shift: f64) -> Vec<u8> {
    let mut t = Aligned::with_capacity(2, rows);
    for r in 0..rows {
        t.mz.push(150.0 + shift + r as f64 * 0.5);
        t.rt.push(1.0 + r as f64 * 0.1);
        for k in 0..2 {
            t.area.push(1e5 + (r * 3 + k) as f64);
            t.height.push(1e4);
            t.apex_rt.push(1.0 + r as f32 * 0.1);
            t.width.push(0.1);
            t.state.push(CELL_DETECTED);
        }
    }
    write_table(&t, &Recipe::default(), &Origin::default())
}

fn samples_text() -> String {
    let n: Vec<(String, String)> = (0..2)
        .map(|i| (format!("s{i}.mzML"), "00".repeat(32)))
        .collect();
    samples::to_json(&propose(&n))
}

fn call(st: &State, p: Value) -> mzlab_core::Result<String> {
    st.op_feat("feat/table", &p).map(|a| match a {
        Answer::Text(t) => t,
        Answer::Bytes(_) => panic!("a text"),
    })
}

fn view(st: &State, sha: &str) -> mzlab_core::Result<String> {
    call(
        st,
        json!({"kind": "view", "samples": samples_text(), "spec": "", "sha256": sha, "polarity": 1}),
    )
}

#[test]
fn a_table_the_page_holds_answers_as_the_table_of_a_step() {
    let st = State::new();
    let flow = table(12, 0.0);
    let sha = sha_hex(&flow);
    // the bug: the table of a Flow run was never in the app
    assert_eq!(view(&st, &sha).unwrap_err().key, "error.featState");
    assert_eq!(
        call(&st, json!({"kind": "hold", "sha256": sha})).unwrap(),
        "{\"held\":false}"
    );
    // bytes that are not the named table are refused and nothing is held
    let other = to_base64(&table(3, 7.0));
    assert_eq!(
        call(&st, json!({"kind": "hold", "sha256": sha, "base64": other}))
            .unwrap_err()
            .key,
        "error.badTable"
    );
    assert_eq!(view(&st, &sha).unwrap_err().key, "error.featState");
    assert_eq!(
        call(
            &st,
            json!({"kind": "hold", "sha256": sha, "base64": to_base64(&flow)})
        )
        .unwrap(),
        "{\"held\":true}"
    );
    let want = view_json(&mut Slice(&flow), flow.len() as u64, &samples_text(), "").unwrap();
    assert_eq!(view(&st, &sha).unwrap(), want);
    // the step's table is still the one of a call that names no table, and is answered by its own SHA-256
    let step = table(5, 3.0);
    st.feat_lock().table = Some(step.clone());
    assert_eq!(
        call(&st, json!({"kind": "hold", "sha256": sha_hex(&step)})).unwrap(),
        "{\"held\":true}"
    );
    assert_eq!(view(&st, &sha).unwrap(), want);
    assert_eq!(
        call(
            &st,
            json!({"kind": "view", "samples": samples_text(), "spec": ""})
        )
        .unwrap(),
        view_json(&mut Slice(&step), step.len() as u64, &samples_text(), "").unwrap()
    );
}

#[test]
fn only_the_latest_held_tables_are_kept() {
    let st = State::new();
    let shas: Vec<String> = (0..=HELD)
        .map(|k| {
            let t = table(4, k as f64);
            call(
                &st,
                json!({"kind": "hold", "sha256": sha_hex(&t), "base64": to_base64(&t)}),
            )
            .unwrap();
            sha_hex(&t)
        })
        .collect();
    assert_eq!(view(&st, &shas[0]).unwrap_err().key, "error.featState");
    for s in &shas[1..] {
        assert!(view(&st, s).is_ok());
    }
    // `feat/clear` forgets them too
    st.op_feat("feat/clear", &json!({})).unwrap();
    assert_eq!(view(&st, &shas[HELD]).unwrap_err().key, "error.featState");
}

#[test]
fn the_table_an_interpretation_replaces_stays_readable_by_its_sha() {
    // `feat/interp/build` replaces the step's table with the same table plus the interpretation block; the view's row traces and MS2 export still name the
    // table it opened, which answered `error.featState` once the interpretation of a row had been shown
    let st = State::new();
    let (step, interp) = (table(6, 0.0), table(6, 0.25));
    st.feat_lock().table = Some(step.clone());
    let sha = sha_hex(&step);
    let want = view(&st, &sha).unwrap();
    super::replace_step(&mut st.feat_lock(), interp.clone());
    assert_eq!(view(&st, &sha).unwrap(), want);
    assert!(view(&st, &sha_hex(&interp)).is_ok());
    // a call that names no table reads the new one
    assert_eq!(
        call(
            &st,
            json!({"kind": "view", "samples": samples_text(), "spec": ""})
        )
        .unwrap(),
        view(&st, &sha_hex(&interp)).unwrap()
    );
    // the provenance of a report names the table's file the page gives (`table_sha256`), as the site does, not the table with the block the app reads
    let report = |extra: Value| {
        let mut p = json!({"kind": "report", "samples": samples_text(), "spec": "", "sha256": sha_hex(&interp), "polarity": 1});
        p.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        call(&st, p).unwrap()
    };
    let site = mzlab_ops::run::table::core::report_json(
        &mut Slice(&interp),
        interp.len() as u64,
        &samples_text(),
        "",
        &sha,
    )
    .unwrap();
    assert_eq!(report(json!({"table_sha256": sha})), site);
    assert!(report(json!({})).contains(&sha_hex(&interp)));
}

#[test]
fn three_disk_tables_keep_the_active_one() {
    let st = State::new();
    let first = sha_hex(&table(4, 0.0));
    for k in 0..3 {
        let t = table(4, k as f64);
        call(
            &st,
            json!({"kind":"hold", "sha256":sha_hex(&t), "base64":to_base64(&t), "keep_sha256":first}),
        )
        .unwrap();
        assert!(view(&st, &first).is_ok());
        assert!(view(&st, &sha_hex(&t)).is_ok());
    }
}
