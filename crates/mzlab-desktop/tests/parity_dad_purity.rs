//! `dad purity` of the CLI holds the bytes of the app's `lr_pda_purity` (the site's `item_pda_purity` runs the same `itemroutes::pda_purity`): the similarity
//! of the spectra across one UV peak to its apex, with the noise threshold, a band and a given threshold.
use mzlab_desktop::rpc::Answer;
use mzlab_desktop::State;
use serde_json::json;
use std::path::{Path, PathBuf};

const NAME: &str = "FullScan-10min.mzML";

fn example() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../mzlab/web/esempi")
        .join(NAME)
}

#[test]
fn the_cli_dad_purity_holds_the_bytes_of_the_app_route() {
    let dir = tempfile::tempdir().unwrap();
    let st = State::new();
    st.set_data_folder(dir.path().join("app"));
    st.set_index_folder(dir.path().join("idx")).unwrap();
    let (fid, _) = st.pick(example()).unwrap();
    st.rpc("lr_put", &json!({"name": NAME, "fid": fid}), &[])
        .unwrap();
    st.rpc("lr_index", &json!({"name": NAME}), &[]).unwrap();
    // (the app's parameters, the CLI's options): the page leaves the band out when it covers every wavelength
    let cases = [
        (
            json!({"name": NAME, "rt0": 6.9, "rt1": 7.25}),
            vec!["--rt", "6.9,7.25"],
        ),
        (
            json!({"name": NAME, "rt0": 6.9, "rt1": 7.25, "nm0": 220.0, "nm1": 320.0, "set": "{\"min_rel\":0.2,\"threshold_deg\":5}"}),
            vec![
                "--rt",
                "6.9,7.25",
                "--nm",
                "220,320",
                "--set",
                "min_rel=0.2,threshold_deg=5",
            ],
        ),
    ];
    for (p, opts) in cases {
        let want = match st.rpc("lr_pda_purity", &p, &[]).unwrap() {
            Answer::Text(t) => t,
            Answer::Bytes(_) => panic!("bytes"),
        };
        assert!(want.starts_with("{\"schema\":\"dad-purity/1\""), "{want}");
        let mut args: Vec<String> = ["dad", "purity"].iter().map(|s| s.to_string()).collect();
        args.push(example().to_string_lossy().into_owned());
        args.extend(opts.iter().map(|s| s.to_string()));
        let o = mzlab_cli::execute(&args);
        assert_eq!(o.code, 0, "{args:?}: {}", o.stderr);
        assert_eq!(
            String::from_utf8(o.stdout).unwrap(),
            want + "\n",
            "{args:?}"
        );
    }
}
