//! «Variants» of the map feature table in the app: the route `lr_estimate_opt` on two open example files answers the bytes of
//! `mzlab-cli estimate FILE... --optimize --json` without its citation (the page and the CLI share one engine).

use mzlab_desktop::rpc::Answer;
use mzlab_desktop::State;
use serde_json::json;

const FILES: [&str; 2] = ["HRMS-0min.mzML", "HRMS-10min.mzML"];

#[test]
fn the_route_answers_the_bytes_of_the_cli_without_its_citation() {
    let esempi = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../mzlab/web/esempi");
    let data = tempfile::tempdir().unwrap();
    let st = State::new();
    st.set_data_folder(data.path().join("app"));
    st.set_index_folder(data.path().join("idx")).unwrap();
    for name in FILES {
        let (id, _) = st.pick(esempi.join(name)).unwrap();
        st.rpc("lr_put", &json!({"name": name, "fid": id}), &[])
            .unwrap();
    }
    let got = match st
        .rpc(
            "lr_estimate_opt",
            &json!({"names": FILES, "files": 4}),
            &[],
        )
        .unwrap()
    {
        Answer::Text(t) => t,
        Answer::Bytes(_) => panic!("bytes"),
    };
    let mut args: Vec<String> = FILES
        .iter()
        .map(|n| esempi.join(n).to_string_lossy().into_owned())
        .collect();
    args.extend(["estimate", "--optimize", "--json"].map(String::from));
    args.rotate_right(3);
    let cli = mzlab_cli::execute(&args);
    assert_eq!(cli.code, 0, "{}", cli.stderr);
    let cli = String::from_utf8(cli.stdout).unwrap();
    let (body, _) = cli.rsplit_once(",\"citation\":").expect("a citation");
    assert_eq!(got.trim_end(), format!("{body}}}"));
}
