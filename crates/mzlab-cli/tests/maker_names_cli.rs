//! `mzlab-cli file items` names the experiment as the instrument software does (`info.scan_names`, `scanname.rs`): every read mode of the
//! synthetic SCIEX matrix (`tools/wiff_modes.py`) and a Thermo example. Skipped without python3 (`MZLAB_GOLDEN_STRICT=1` fails instead).

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

fn items(file: &Path) -> Vec<(String, Vec<String>)> {
    let o = Command::new(env!("CARGO_BIN_EXE_mzlab-cli"))
        .args(["file", "items"])
        .arg(file)
        .arg("--no-points")
        .output()
        .unwrap();
    assert!(
        o.status.success(),
        "{}: {}",
        file.display(),
        String::from_utf8_lossy(&o.stderr)
    );
    let v: Value = serde_json::from_slice(&o.stdout).unwrap();
    v["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| {
            let names = i["info"]["scan_names"]
                .as_array()
                .unwrap()
                .iter()
                .map(|n| n.as_str().unwrap().to_string())
                .collect();
            (i["info"]["kind"].as_str().unwrap().to_string(), names)
        })
        .collect()
}

fn one(kind: &str, names: &[&str]) -> Vec<(String, Vec<String>)> {
    vec![(
        kind.to_string(),
        names.iter().map(|n| n.to_string()).collect(),
    )]
}

#[test]
fn sciex_modes_carry_the_analyst_name() {
    let out = std::env::temp_dir().join(format!("mzlab_maker_names_{}", std::process::id()));
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/wiff_modes.py");
    if !Command::new("python3")
        .arg(script)
        .arg(&out)
        .output()
        .is_ok_and(|o| o.status.success())
    {
        assert!(
            std::env::var("MZLAB_GOLDEN_STRICT").is_err(),
            "python3 not available"
        );
        eprintln!("SKIP: python3 not available");
        return;
    }
    let dir = out.join("modi");
    for (mode, kind, name) in [
        ("Q1", "full", "Q1 MS"),
        ("EMS", "full", "EMS"),
        ("EPI", "ms2", "EPI"),
        ("PI", "ms2", "Product Ion"),
        ("MS3", "ms2", "MS3"),
        ("PREC", "ms2", "Precursor Ion"),
        ("NL", "ms2", "Neutral Loss"),
    ] {
        assert_eq!(
            items(&dir.join(format!("{mode}.wiff"))),
            one(kind, &[name]),
            "{mode}"
        );
    }
    // MRM: the generic kind says it all
    assert_eq!(items(&dir.join("MRM.wiff")), one("mrm", &[]));
    let _ = std::fs::remove_dir_all(&out);
}

#[test]
fn a_thermo_dda_names_its_survey_and_its_product_scans() {
    let f: PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../mzlab/web/esempi/HRMS-0min.mzML");
    let got = items(&f);
    assert_eq!(
        got,
        [one("full", &["Full ms"]), one("ms2", &["Full ms2"])].concat()
    );
}
