//! `spectrum export` in the app (`rpc.rs` op `specexport`), in the CLI and in the site: one synthetic MS2 spectrum is written as MGF, MSP, a MassBank record and a SIRIUS `.ms`.
//! The CLI reads the scan from an mzML; the app's rpc and `mzlab_lib::specexport` (what the library `.wasm` exports) get the same spectrum as data and give the same document,
//! and the `.wasm` too when `MZLAB_SPECEXPORT_WASM_PKG` names its package (`tests/test_spectrum_export_wasm.py`). The SIRIUS text equals the block of the feature-table writer.
use mzlab_desktop::rpc::Answer;
use mzlab_desktop::State;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Command;

/// An mzML of one product-ion scan at 1 min: precursor 253.1, collision energy 35, centroids (numbers invented).
fn mzml() -> Vec<u8> {
    use mzlab_core::mzmlwrite::{Header, MzmlWriter, SpectrumExtra};
    let mut w = MzmlWriter::new(Vec::new(), &Header::default()).unwrap();
    w.open_spectra(1).unwrap();
    let s = mzlab_core::mzml::Spectrum {
        index: 0,
        id: "scan=1".into(),
        level: 2,
        rt: 1.0,
        polarity: 1,
        filter: "FTMS + c ESI d Full ms2 253.1@hcd35.00 [50.00-300.00]".into(),
        precursor: Some(253.1),
        mz: vec![110.0713, 138.0662, 195.0877],
        intensity: vec![12000.0, 100000.0, 30000.25],
        ..Default::default()
    };
    w.spectrum_with(
        &s,
        &SpectrumExtra {
            ce: Some(35.0),
            ..Default::default()
        },
    )
    .unwrap();
    w.close_spectra().unwrap();
    w.finish().unwrap()
}

struct Setup {
    dir: tempfile::TempDir,
    file: PathBuf,
    st: State,
}

fn setup() -> Setup {
    let dir = tempfile::tempdir().unwrap();
    let st = State::new();
    st.set_data_folder(dir.path().join("app"));
    st.set_index_folder(dir.path().join("idx")).unwrap();
    let file = dir.path().join("a.mzML");
    std::fs::write(&file, mzml()).unwrap();
    Setup { dir, file, st }
}

fn text_of(a: Answer) -> String {
    match a {
        Answer::Text(t) => t,
        Answer::Bytes(_) => panic!("bytes"),
    }
}

/// The CLI's document for the scan, with the parameters as `--set` and `--adduct`.
fn cli(s: &Setup, to: &str, adduct: Option<&str>, set: &[&str]) -> mzlab_cli::Outcome {
    let mut a: Vec<String> = ["spectrum", "export"].map(String::from).to_vec();
    a.push(s.file.to_string_lossy().into_owned());
    a.extend(["--format", to, "--scan", "1", "--json"].map(String::from));
    if let Some(x) = adduct {
        a.extend(["--adduct".to_string(), x.to_string()]);
    }
    for x in set {
        a.extend(["--set".to_string(), x.to_string()]);
    }
    mzlab_cli::execute(&a)
}

/// The `.wasm` through Node, `{s}` or `{e}`.
fn wasm(s: &Setup, to: &str, params: &str, spectrum: &str) -> Option<Value> {
    let pkg = std::env::var("MZLAB_SPECEXPORT_WASM_PKG").ok()?;
    let (p, q) = (
        s.dir.path().join("params.json"),
        s.dir.path().join("spectrum.json"),
    );
    std::fs::write(&p, params).unwrap();
    std::fs::write(&q, spectrum).unwrap();
    let out = Command::new("node")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/specexport_wasm_node.js"))
        .args([Path::new(&pkg), Path::new(to), &p, &q])
        .output()
        .expect("node runs");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    Some(serde_json::from_slice(&out.stdout).unwrap())
}

const MB: [&str; 10] = [
    "name=Example compound",
    "smiles=CCO",
    "inchikey=LFQSCWFLJHTTHZ-UHFFFAOYSA-N",
    "formula=C2H6O",
    "contributor=Example_Lab",
    "id=EX000001",
    "authors=A. Author, B. Author",
    "instrument=Example instrument",
    "itype=LC-ESI-QFT",
    "date=2026.01.15",
];

/// The spectrum the CLI builds from the scan, as data: the intensities are the route's (one decimal), which the site reads too.
fn spectrum(act: &str) -> String {
    json!({"mz": [110.0713, 138.0662, 195.0877], "it": [12000.0, 100000.0, 30000.2], "prec": 253.1, "rt": 1.0, "sid": 1, "file": "a.mzML", "polarity": 1, "ce": 35.0, "act": act}).to_string()
}

fn params(to: &str, adduct: Option<&str>, set: &[&str]) -> String {
    let mut m = serde_json::Map::new();
    for x in set {
        let (k, v) = x.split_once('=').unwrap();
        m.insert(k.into(), json!(v));
    }
    if let Some(a) = adduct {
        m.insert("adduct".into(), json!(a));
    }
    let _ = to;
    Value::Object(m).to_string()
}

#[test]
fn every_format_is_the_same_in_the_app_the_cli_and_the_wasm() {
    let s = setup();
    let mb: Vec<&str> = [&MB[..], &["license=CC BY", "comment=synthetic"]].concat();
    let cases: [(&str, Option<&str>, Vec<&str>); 6] = [
        ("mgf", None, vec![]),
        ("amdis", None, vec![]),
        ("msp", None, vec![]),
        ("msp", Some("[M+Na]+"), vec![]),
        (
            "sirius",
            Some("[M+H]+"),
            vec!["name=Example feature", "formula=C2H6O"],
        ),
        ("massbank", Some("[M+H]+"), mb),
    ];
    // the activation the scan record gives (the CLI reads it from the file)
    let o = cli(&s, "mgf", None, &[]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let probe: Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(probe["n"], 1);
    for (to, adduct, set) in cases {
        let o = cli(&s, to, adduct, &set);
        assert_eq!(o.code, 0, "{to}: {}", o.stderr);
        let got = String::from_utf8(o.stdout)
            .unwrap()
            .trim_end_matches('\n')
            .to_string();
        let spec = spectrum(&act_of(&s));
        let p = params(to, adduct, &set);
        let want = mzlab_lib::specexport::export_text(to, &p, &spec).unwrap();
        let app = text_of(
            s.st.rpc(
                "specexport",
                &json!({"format": to, "params": p, "spectra": spec}),
                &[],
            )
            .unwrap(),
        );
        assert_eq!(app, want, "{to}: app");
        assert_eq!(got, want, "{to}: cli");
        if let Some(w) = wasm(&s, to, &p, &spec) {
            assert_eq!(w["s"].as_str(), Some(want.as_str()), "{to}: wasm {w}");
        }
    }
}

/// The activation of the scan as the CLI wrote it into the MassBank record (empty when the file names none).
fn act_of(s: &Setup) -> String {
    let mb: Vec<&str> = [&MB[..], &["license=CC BY"]].concat();
    let o = cli(s, "massbank", Some("[M+H]+"), &mb);
    let v: Value = serde_json::from_slice(&o.stdout).unwrap();
    v["text"]
        .as_str()
        .unwrap()
        .lines()
        .find_map(|l| l.strip_prefix("AC$MASS_SPECTROMETRY: FRAGMENTATION_MODE "))
        .unwrap_or("")
        .to_lowercase()
}

#[test]
fn the_sirius_block_is_the_one_of_the_feature_table_writer() {
    use mzlab_core::specwrite::{sirius_compound, Ms2Block, SiriusCompound};
    let spec = spectrum("");
    let doc: Value = serde_json::from_str(
        &mzlab_lib::specexport::export_text(
            "sirius",
            r#"{"adduct":"[M+H]+","name":"feature_7"}"#,
            &spec,
        )
        .unwrap(),
    )
    .unwrap();
    let peaks = [
        (110.0713, 12000.0),
        (138.0662, 100000.0),
        (195.0877, 30000.2),
    ];
    let mut want = format!("{}\n", mzlab_core::specwrite::SIRIUS_HEADER);
    sirius_compound(
        &mut want,
        &SiriusCompound {
            name: "feature_7",
            mass: 253.1,
            ion: "[M+H]+",
            formula: None,
            rt_min: Some(1.0),
            ms1: &[],
            ms2: &[Ms2Block {
                collision: Some("35"),
                peaks: &peaks,
            }],
        },
    );
    assert_eq!(doc["text"].as_str(), Some(want.as_str()));
    // and the table writer's lines for the same spectrum, `>ms2` instead of the energy
    assert!(want.contains(">rt 60s\n>collision 35\n110.0713 12000\n"));
}

#[test]
fn exit_codes_and_the_assumed_adduct() {
    let s = setup();
    // an incomplete record: 1, the missing fields on stderr
    let o = cli(&s, "massbank", Some("[M+H]+"), &[]);
    assert_eq!(o.code, 1);
    assert!(o.stderr.contains("error:"), "{}", o.stderr);
    // an unknown scan: 5; a missing file: 4; a usage error: 2
    let mut a: Vec<String> = ["spectrum", "export"].map(String::from).to_vec();
    a.push(s.file.to_string_lossy().into_owned());
    a.extend(["--format", "mgf", "--scan", "99"].map(String::from));
    assert_eq!(mzlab_cli::execute(&a).code, 5);
    let a: Vec<String> = [
        "spectrum",
        "export",
        "--format",
        "mgf",
        "--spectrum",
        "/nonexistent/x.json",
    ]
    .map(String::from)
    .to_vec();
    assert_eq!(mzlab_cli::execute(&a).code, 4);
    let a: Vec<String> = ["spectrum", "export", "--format", "nope", "--spectrum", "x"]
        .map(String::from)
        .to_vec();
    assert_eq!(mzlab_cli::execute(&a).code, 2);
    // the adduct nobody chose is written, logged and on stderr
    let o = cli(&s, "msp", None, &[]);
    assert_eq!(o.code, 0);
    let v: Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(v["adduct"], json!({"value": "[M+H]+", "source": "assumed"}));
    assert!(
        o.stderr.contains("warning:") && o.stderr.contains("[M+H]+"),
        "{}",
        o.stderr
    );
}

/// The `.wasm`'s `spectrum_export_options` through Node, `{s}` or `{e}`.
fn wasm_options(s: &Setup, analyzers: &str) -> Option<Value> {
    let pkg = std::env::var("MZLAB_SPECEXPORT_WASM_PKG").ok()?;
    let a = s.dir.path().join("analyzers.json");
    std::fs::write(&a, analyzers).unwrap();
    let out = Command::new("node")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/specexport_wasm_node.js"))
        .args([Path::new(&pkg), Path::new("--options"), &a])
        .output()
        .expect("node runs");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    Some(serde_json::from_slice(&out.stdout).unwrap())
}

/// A table of features as mzFinder hands it over (numbers invented): one with MS1 and MS2, one negative, one without MS2.
fn features() -> String {
    json!({"features": [
        {"id": "1:pos", "mz": 184.1332, "rt": 5.2, "polarity": 1, "ms1": {"mz": [184.1332, 185.1366], "it": [100000.0, 9000.0]}, "ms2": {"prec": 184.1333, "mz": [110.0713, 138.0662], "it": [12000.25, 100000.0]}},
        {"id": 7, "mz": 301.1, "rt": 1.0, "polarity": -1, "ms1": null, "ms2": {"prec": 0, "mz": [100.0], "it": [5.0]}},
        {"id": "9", "mz": 200.0, "rt": 2.0, "polarity": 1, "ms2": null}
    ]})
    .to_string()
}

/// The text the features of `features()` give: the blocks of the feature-table writer (`sirius_feature`, what the Flow table export writes), the ion the polarity's.
fn features_text() -> String {
    use mzlab_core::specwrite::{sirius_feature, SiriusFeature, SIRIUS_HEADER};
    let mut text = format!("{SIRIUS_HEADER}\n");
    for (name, mass, ion, rt, ms1, ms2) in [
        (
            "feature_1_pos",
            184.1333,
            "[M+H]+",
            5.2,
            &[(184.1332, 100000.0), (185.1366, 9000.0)][..],
            &[(110.0713, 12000.25), (138.0662, 100000.0)][..],
        ),
        (
            "feature_7",
            301.1,
            "[M-H]-",
            1.0,
            &[][..],
            &[(100.0, 5.0)][..],
        ),
    ] {
        sirius_feature(
            &mut text,
            &SiriusFeature {
                name,
                mass,
                ion,
                rt_min: Some(rt),
                ms1,
                ms2,
            },
        );
    }
    text
}

#[test]
fn a_table_of_features_is_the_same_in_the_app_the_cli_and_the_wasm() {
    let s = setup();
    let doc = features();
    let want = mzlab_lib::specexport::export_text("sirius", "{}", &doc).unwrap();
    let text = features_text();
    let v: Value = serde_json::from_str(&want).unwrap();
    assert_eq!(v["text"].as_str(), Some(text.as_str()));
    assert_eq!(v["n"], 2);
    let keys: Vec<&str> = v["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| w["key"].as_str().unwrap())
        .collect();
    assert_eq!(
        keys,
        [
            "warn.export.adductAssumed",
            "warn.export.adductAssumed",
            "warn.export.skipped"
        ]
    );
    let app = text_of(
        s.st.rpc(
            "specexport",
            &json!({"format": "sirius", "params": "{}", "spectra": doc}),
            &[],
        )
        .unwrap(),
    );
    assert_eq!(app, want, "app");
    let f = s.dir.path().join("features.json");
    std::fs::write(&f, &doc).unwrap();
    let a: Vec<String> = [
        "spectrum",
        "export",
        "--format",
        "sirius",
        "--json",
        "--spectrum",
    ]
    .map(String::from)
    .into_iter()
    .chain([f.to_string_lossy().into_owned()])
    .collect();
    let o = mzlab_cli::execute(&a);
    assert_eq!(o.code, 0, "{}", o.stderr);
    assert_eq!(
        String::from_utf8(o.stdout).unwrap().trim_end_matches('\n'),
        want,
        "cli"
    );
    assert!(o.stderr.contains("[M-H]-"), "{}", o.stderr);
    if let Some(w) = wasm(&s, "sirius", "{}", &doc) {
        assert_eq!(w["s"].as_str(), Some(want.as_str()), "wasm {w}");
    }
    // a table of features is a SIRIUS file only: any other format is a usage error (2)
    let a: Vec<String> = ["spectrum", "export", "--format", "mgf", "--spectrum"]
        .map(String::from)
        .into_iter()
        .chain([f.to_string_lossy().into_owned()])
        .collect();
    assert_eq!(mzlab_cli::execute(&a).code, 2);
}

#[test]
fn the_options_are_the_same_in_the_app_the_cli_and_the_wasm() {
    let s = setup();
    let lists = [
        ("[\"quadrupole\",\"orbitrap\"]", "LC-ESI-QFT"),
        ("[\"orbitrap\"]", "LC-ESI-ITFT"),
        ("[\"quadrupole\",\"time-of-flight\"]", "LC-ESI-QTOF"),
        ("[\"radial ejection linear ion trap\"]", "LC-ESI-IT"),
        ("[]", "LC-ESI-"),
    ];
    for (analyzers, itype) in lists {
        let want = mzlab_lib::specexport::options_text(analyzers).unwrap();
        let v: Value = serde_json::from_str(&want).unwrap();
        assert_eq!(v["instrument_type"], itype, "{analyzers}");
        assert_eq!(
            v["adducts"].as_array().unwrap().len(),
            mzlab_lib::specexport::ADDUCTS.len()
        );
        let app = text_of(
            s.st.rpc("specexportoptions", &json!({"analyzers": analyzers}), &[])
                .unwrap(),
        );
        assert_eq!(app, want, "app {analyzers}");
        if let Some(w) = wasm_options(&s, analyzers) {
            assert_eq!(w["s"].as_str(), Some(want.as_str()), "wasm {w}");
        }
    }
    // the CLI reads the analyzers of the file; without a file it is the empty list
    let o = mzlab_cli::execute(&["spectrum", "export", "--options"].map(String::from));
    assert_eq!(o.code, 0, "{}", o.stderr);
    assert_eq!(
        String::from_utf8(o.stdout).unwrap().trim_end_matches('\n'),
        mzlab_lib::specexport::options_text("[]").unwrap()
    );
    let a: Vec<String> = [
        "spectrum".to_string(),
        "export".into(),
        s.file.to_string_lossy().into_owned(),
        "--options".into(),
    ]
    .to_vec();
    let o = mzlab_cli::execute(&a);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let v: Value = serde_json::from_slice(&o.stdout).unwrap();
    let names = serde_json::to_string(&v["analyzers"]).unwrap();
    assert_eq!(
        serde_json::to_string(&v).unwrap(),
        serde_json::to_string(
            &serde_json::from_str::<Value>(&mzlab_lib::specexport::options_text(&names).unwrap())
                .unwrap()
        )
        .unwrap()
    );
    // a missing file: 4
    let o = mzlab_cli::execute(
        &["spectrum", "export", "/nonexistent/a.mzML", "--options"].map(String::from),
    );
    assert_eq!(o.code, 4, "{}", o.stderr);
}
