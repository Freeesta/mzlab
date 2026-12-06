//! `raw profile` in the app (`rpc.rs` op `rawprofile`, the `/api/rawxic` answers of the files with a `samples/1` text) gives `quantity`, `shape_set`,
//! `rows` and `series` byte for byte as `mzlab-cli raw profile` on the same files: a series that rises and three washes that decay, on ion-count data;
//! with `figure=1` it answers the SVG that `--figure` writes.
//! The wasm leg is `tests/test_raw_profile_wasm.py`.
use mzlab_core::idxread::Index;
use mzlab_core::mzidx::build_mzml_to_vec;
use mzlab_core::mzml::Spectrum;
use mzlab_core::mzmlwrite::{Header, MzmlWriter};
use mzlab_core::routes::{Query, Routes};
use mzlab_core::samples::{to_json, Sample};
use mzlab_core::upload::prepare;
use mzlab_desktop::rpc::Answer;
use mzlab_desktop::State;
use serde_json::json;

/// 200 SIM scans (200 cps per ion) with a peak of `top` ions at m/z 250.3 around 2.7 min.
fn mzml(top: f64) -> Vec<u8> {
    let h = Header {
        run: "r".into(),
        ..Default::default()
    };
    let mut w = MzmlWriter::new(Vec::new(), &h).unwrap();
    w.open_spectra(200).unwrap();
    for i in 0..200 {
        let x = (i as f64 - 85.0) / 3.0;
        let ions = (top * (-x * x).exp()).round();
        w.spectrum(&Spectrum {
            index: i,
            id: format!("scan={}", i + 1),
            level: 1,
            rt: 1.0 + i as f64 * 0.02,
            polarity: 1,
            filter: "+ SIM ms [150.000-251.000]".into(),
            mz: vec![150.3, 250.3],
            intensity: vec![200.0, (ions * 200.0) as f32],
            ..Default::default()
        })
        .unwrap();
    }
    w.close_spectra().unwrap();
    w.finish().unwrap()
}

/// The `/api/rawxic` answer of one file, from the index the app holds for it.
fn answer(bytes: &[u8], name: &str, query: &str) -> String {
    let mut src = bytes.to_vec();
    let p = prepare(&mut src, bytes.len() as u64, name).unwrap();
    let idx = build_mzml_to_vec(&p.table, bytes, 64 << 20).unwrap().0;
    let n = idx.len() as u64;
    let mut r = Routes::new(Index::open(idx, n).unwrap());
    r.raw_xic_route(&Query::parse(query)).unwrap().unwrap()
}

/// `quantity` to the end of `series` (the `quantity` right before `shape_set`; the CLI's `query` and `provenance` hold one too).
fn body(doc: &str) -> &str {
    let set = doc.find(",\"shape_set\":").unwrap();
    let end = set + doc[set..].find(",\"warnings\":").unwrap();
    &doc[doc[..set].rfind("\"quantity\":").unwrap()..end]
}

/// Series A at 0, 1, 2 and 4 h and three washes, written to `dir`: the paths, the `samples/1` text and the `[{file, answer}]` items of the app.
fn campaign(dir: &std::path::Path) -> (Vec<String>, String, Vec<String>) {
    let plan: [(&str, f64, Option<f64>); 7] = [
        ("A0.mzML", 0.0, Some(0.0)),
        ("A1.mzML", 6.0, Some(1.0)),
        ("A2.mzML", 12.0, Some(2.0)),
        ("A4.mzML", 20.0, Some(4.0)),
        ("W1.mzML", 20.0, None),
        ("W2.mzML", 4.0, None),
        ("W3.mzML", 0.0, None),
    ];
    let (mut paths, mut cs, mut parts) = (Vec::new(), Vec::new(), Vec::new());
    for (k, (name, top, t)) in plan.iter().enumerate() {
        let bytes = mzml(*top);
        let f = dir.join(name);
        std::fs::write(&f, &bytes).unwrap();
        paths.push(f.to_string_lossy().into_owned());
        parts.push(format!(
            "{{\"file\":\"{name}\",\"answer\":{}}}",
            answer(&bytes, name, "mz=250.3&rt=2.4,3.0&da=0.3")
        ));
        let mut c = Sample::new(name, "", k as u32 + 1);
        match t {
            Some(t) => {
                c.series = "A".into();
                c.set_time(Some(*t), "h");
            }
            None => {
                c.kind = "blank".into();
                c.blank_kind = Some("wash".into());
            }
        }
        cs.push(c);
    }
    (paths, to_json(&cs), parts)
}

#[test]
fn the_app_profile_is_the_bytes_of_the_cli() {
    let dir = tempfile::tempdir().unwrap();
    let (paths, samples, parts) = campaign(dir.path());
    let sp = dir.path().join("samples.json");
    std::fs::write(&sp, &samples).unwrap();
    let st = State::new();
    st.set_data_folder(dir.path().join("app"));
    for (flags, query) in [
        (vec![], ""),
        (
            vec!["--quantity", "height", "--set", "rho_min=0.9"],
            "quantity=height&rho_min=0.9",
        ),
    ] {
        let mut args: Vec<String> = ["raw", "profile"].map(String::from).to_vec();
        args.extend(paths.iter().cloned());
        args.extend(
            [
                "--mz",
                "250.3",
                "--rt",
                "2.4,3.0",
                "--da",
                "0.3",
                "--samples",
                &sp.to_string_lossy(),
            ]
            .map(String::from),
        );
        args.extend(flags.iter().map(|s| s.to_string()));
        let o = mzlab_cli::execute(&args);
        assert_eq!(o.code, 0, "{}", o.stderr);
        let cli = String::from_utf8(o.stdout).unwrap();
        let got = match st
            .rpc(
                "rawprofile",
                &json!({"answers": format!("[{}]", parts.join(",")), "samples": samples, "query": query}),
                &[],
            )
            .unwrap()
        {
            Answer::Text(t) => t,
            Answer::Bytes(_) => panic!("bytes"),
        };
        assert_eq!(body(&got), body(&cli), "{query}");
        assert!(got.contains("\"shape\":\"decay\""), "{got}");
        // the figure: the app's SVG is the file the CLI writes
        let fig = dir.path().join("profile.svg");
        args.extend(["--figure".to_string(), fig.to_string_lossy().into_owned()]);
        assert_eq!(mzlab_cli::execute(&args).code, 0);
        let q = if query.is_empty() {
            "figure=1".to_string()
        } else {
            format!("{query}&figure=1")
        };
        let svg = match st
            .rpc(
                "rawprofile",
                &json!({"answers": format!("[{}]", parts.join(",")), "samples": samples, "query": q}),
                &[],
            )
            .unwrap()
        {
            Answer::Text(t) => t,
            Answer::Bytes(_) => panic!("bytes"),
        };
        assert_eq!(svg, std::fs::read_to_string(&fig).unwrap(), "{query}");
    }
    // a refused value is the engine's error
    assert!(st
        .rpc(
            "rawprofile",
            &json!({"answers": "[]", "samples": samples, "query": "quantity=volume"}),
            &[]
        )
        .is_err());
}
