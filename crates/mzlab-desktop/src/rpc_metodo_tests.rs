//! `lr_metodo` and `lr_metodo_m` of the app answer as the document of the core that the site's `.wasm` and the CLI use (`rpc.unknown` before).
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use crate::rpc::Answer;
use crate::State;
use serde_json::json;

fn text(a: Answer) -> String {
    match a {
        Answer::Text(t) => t,
        Answer::Bytes(_) => String::from("bytes"),
    }
}

#[test]
fn lr_metodo_gives_the_method_of_the_file_as_the_site_does() {
    let ex = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../mzlab/web/esempi/FullScan-10min.mzML");
    let data = tempfile::tempdir().unwrap();
    let st = State::new();
    st.set_data_folder(data.path().join("app"));
    st.set_index_folder(data.path().join("idx")).unwrap();
    let (id, _) = st.pick(ex.clone()).unwrap();
    let name = "FullScan-10min.mzML";
    let r = |op: &str, p: serde_json::Value| st.rpc(op, &p, &[]).map(text);
    r("lr_put", json!({"name": name, "fid": id})).unwrap();
    r("lr_index", json!({"name": name})).unwrap();
    let got: serde_json::Value =
        serde_json::from_str(&r("lr_metodo", json!({"name": name})).unwrap()).unwrap();
    // the document the core reads from the same bytes: the one the file carries, else the header of the file
    let bytes = std::fs::read(&ex).unwrap();
    let mut m = mzlab_core::mzmlhead::Mzml::new(bytes.clone(), bytes.len() as u64);
    let head = m.run_head(mzlab_core::method_fit::DOC_MAX as u64).unwrap();
    let want = mzlab_core::method::from_userparam(&head).or_else(|| {
        m.method(name, mzlab_core::method_fit::DOC_MAX as u64)
            .unwrap()
    });
    match want {
        Some(doc) => {
            assert_eq!(got["source"], "mzml");
            assert_eq!(
                got["method"],
                serde_json::from_str::<serde_json::Value>(&doc).unwrap()
            );
        }
        None => {
            assert_eq!(got["source"], "none");
            assert!(got["method"].is_null());
        }
    }
    // the part of a DDA file asks for the document of its file
    let part: serde_json::Value =
        serde_json::from_str(&r("lr_metodo", json!({"name": format!("{name}#MS1")})).unwrap())
            .unwrap();
    assert_eq!(part, got);
}

#[test]
fn lr_metodo_m_reads_the_buffer_of_a_method_folder() {
    let st = State::new();
    let got = st
        .rpc(
            "lr_metodo_m",
            &json!({"name": "x.m", "names": "", "lens": [], "data": ""}),
            &[],
        )
        .map(text)
        .unwrap();
    assert_eq!(got, mzlab_core::agilent::quant::metodo_m("x.m", &[]));
}
