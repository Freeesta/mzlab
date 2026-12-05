//! `raw xic --sample ID` on the app leg: a multi-sample `.wiff` reaches the app as one registered native per sample (the page sends `nat.c` and `nat.id`),
//! so the sample is chosen at registration and the route `/api/rawxic` answers over that sample's index. Each sample of the two-sample product-ion
//! `prodotto.wiff` (`tools/wiff_riferimento.py`) answers in the app with the members and rows of `mzlab-cli raw xic --sample ID`, byte for byte; the two
//! samples differ. The site leg of the same sample choice is `tests/test_raw_xic_wasm.py`. Needs python3: skipped locally without it, fails in CI.
use mzlab_desktop::rpc::Answer;
use mzlab_desktop::State;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::process::Command;

/// One question with peaks in both samples (the precursor 305.0 products at 190.02, the second experiment at 196.02), and one with nothing there.
const ASKS: [(&str, &[&str]); 2] = [
    (
        "mz=190.02,196.02&rt=2,6&ms_level=2",
        &["--mz", "190.02,196.02", "--rt", "2,6", "--ms-level", "2"],
    ),
    (
        "mz=250&rt=2,6&da=0.3&ms_level=2",
        &[
            "--mz",
            "250",
            "--rt",
            "2,6",
            "--da",
            "0.3",
            "--ms-level",
            "2",
        ],
    ),
];

/// The synthetic `.wiff` files written by the reference script into `dir`; None when python3 cannot run it (a failure in CI).
fn wiffs(dir: &Path) -> Option<PathBuf> {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/wiff_riferimento.py");
    let ok = Command::new("python3")
        .arg(script)
        .arg(dir)
        .status()
        .is_ok_and(|s| s.success());
    if !ok && std::env::var_os("GITHUB_ACTIONS").is_some() {
        panic!("python3 tools/wiff_riferimento.py must run in CI");
    }
    ok.then(|| dir.join("prodotto.wiff"))
}

/// Sample `id` (position `c`) of the pair registered and indexed in a fresh app, open in slot 0, as the page sends a native sample.
fn app_with_sample(root: &Path, wiff: &Path, c: usize, id: u32) -> State {
    let st = State::new();
    st.set_data_folder(root.join("app"));
    st.set_index_folder(root.join("idx")).unwrap();
    let n = wiff.file_name().unwrap().to_str().unwrap().to_string();
    let mut members = Vec::new();
    for (name, p) in [
        (n.clone(), wiff.to_path_buf()),
        (
            format!("{n}.scan"),
            PathBuf::from(format!("{}.scan", wiff.display())),
        ),
    ] {
        let (fid, _) = st.pick(p).unwrap();
        members.push(json!({"name": name, "fid": fid}));
    }
    let name = format!("{n} [{id}]");
    let nat = json!({"key": n, "c": c, "id": id, "centroid": false, "members": members});
    st.rpc("lr_put", &json!({"name": name, "nat": nat}), &[])
        .unwrap();
    st.rpc("lr_index", &json!({"name": name}), &[]).unwrap();
    st.rpc("idxopen", &json!({"slot": 0, "name": name}), &[])
        .unwrap();
    st
}

/// The app's route answer is inside the CLI document: its members (after `{`) and each row (after `file` and `sample`), bytes untouched.
fn inside(route: &str, doc: &str, what: &str) {
    let rows_at = route
        .find(",\"rows\":[")
        .unwrap_or_else(|| panic!("{what}: no rows in {route:.300}"));
    let members = &route[1..rows_at];
    assert!(
        doc.contains(members),
        "{what}:\napp {members:.400}\ncli {doc:.800}"
    );
    let rows = &route[rows_at + 9..route.len() - 2];
    let mut n = 0;
    for row in rows.split(",{\"mz\":") {
        let body = row.trim_start_matches("{\"mz\":");
        assert!(
            doc.contains(&format!("\"mz\":{body}")),
            "{what}: row {body:.300} not in the CLI document"
        );
        n += 1;
    }
    let want = serde_json::from_str::<serde_json::Value>(route).unwrap()["rows"]
        .as_array()
        .unwrap()
        .len();
    assert_eq!(n, want, "{what}: rows split");
}

#[test]
fn each_sample_of_a_wiff_answers_raw_xic_in_the_app_as_the_cli_sample() {
    let dir = tempfile::tempdir().unwrap();
    let Some(wiff) = wiffs(&dir.path().join("in")) else {
        eprintln!("SKIP parity_raw_sample: python3 not available");
        return;
    };
    let file = wiff.to_string_lossy().into_owned();
    let mut first = Vec::new();
    for (c, id) in [(0usize, 1u32), (1, 2)] {
        let root = dir.path().join(format!("s{id}"));
        let st = app_with_sample(&root, &wiff, c, id);
        for (k, (query, flags)) in ASKS.iter().enumerate() {
            let route = match st
                .rpc(
                    "route",
                    &json!({"slot": 0, "path": "/api/rawxic", "query": query}),
                    &[],
                )
                .unwrap()
            {
                Answer::Text(t) => t,
                Answer::Bytes(_) => panic!("{query}: bytes"),
            };
            let mut args = vec!["raw".to_string(), "xic".to_string(), file.clone()];
            args.extend(flags.iter().map(|s| s.to_string()));
            args.extend(["--sample".to_string(), id.to_string()]);
            let o = mzlab_cli::execute(&args);
            assert_eq!(o.code, 0, "{args:?}: {}", o.stderr);
            let doc = String::from_utf8(o.stdout).unwrap();
            inside(&route, &doc, &format!("sample {id} {query}"));
            if k == 0 {
                let v: serde_json::Value = serde_json::from_str(&route).unwrap();
                assert_eq!(v["rows"][0]["verdict"], "peak", "sample {id}: {route:.400}");
                first.push(route);
            }
        }
    }
    // the sample choice is real: the two injections give different answers to the same question
    assert_ne!(first[0], first[1]);
}
