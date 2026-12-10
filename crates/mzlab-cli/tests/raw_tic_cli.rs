//! `mzlab-cli raw info --tic` through the real binary (RAW-OPEN-PREVIEW): on every Thermo `.raw` of the data repository the trace is the reader's index TIC
//! (`readers::tic_ms1`, what the site's engine and the app draw) bit for bit, read from the scan head; an mzML is an entry with its error (exit 1),
//! a missing file exit 4, no file exit 2. The `.raw` cases need the private data repository (`MZLAB_DATI`) and skip without it.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use mzlab_core::readers::{self, FileSet, Limits, Member};

#[path = "../../../tools/dati_percorsi.rs"]
mod dati_percorsi;

fn cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mzlab-cli"))
        .args(args)
        .output()
        .unwrap()
}

fn doc(o: &Output) -> serde_json::Value {
    serde_json::from_slice(&o.stdout)
        .unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&o.stdout)))
}

fn raws() -> Vec<PathBuf> {
    let Some(root) = dati_percorsi::radice() else {
        return Vec::new();
    };
    let mut out: Vec<PathBuf> = std::fs::read_dir(root.join("dati/formati/thermo/raw"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("raw")))
        .collect();
    out.sort();
    out
}

/// The index TIC of the file, as the reader gives it; `None` when the reader refuses the file.
fn index_tic(p: &Path) -> Option<(Vec<f64>, Vec<f64>)> {
    let fs = FileSet {
        members: vec![Member {
            name: p.file_name().unwrap().to_string_lossy().into_owned(),
            dim: std::fs::metadata(p).unwrap().len(),
            data: Box::new(std::fs::File::open(p).unwrap()),
            sha1: None,
        }],
    };
    let mut l = readers::open(fs, &Limits::desktop()).ok()?;
    Some(readers::tic_ms1(l.index(0).ok()?))
}

fn floats(v: &serde_json::Value) -> Vec<u64> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_f64().unwrap().to_bits())
        .collect()
}

#[test]
fn the_tic_of_every_raw_is_the_index_tic() {
    let files = raws();
    if files.is_empty() {
        eprintln!("SKIP: no data repository");
        return;
    }
    let args: Vec<String> = ["raw", "info", "--tic"]
        .iter()
        .map(|s| s.to_string())
        .chain(files.iter().map(|p| p.display().to_string()))
        .collect();
    let o = cli(&args.iter().map(String::as_str).collect::<Vec<_>>());
    // the data repository keeps cut and unfinished files on purpose: their entries carry the error the reader gives (exit 1)
    assert!(
        matches!(o.status.code(), Some(0 | 1)),
        "{}",
        String::from_utf8_lossy(&o.stderr)
    );
    let d = doc(&o);
    assert_eq!(d["schema"], "raw-tic/1");
    let mut read = 0;
    for (p, e) in files.iter().zip(d["files"].as_array().unwrap()) {
        if e.get("error").is_some() {
            assert!(
                index_tic(p).is_none(),
                "{}: the reader opens it",
                p.display()
            );
            continue;
        }
        read += 1;
        let (rt, tic) = index_tic(p).unwrap();
        assert_eq!(e["source"], "scan_head", "{}", p.display());
        assert_eq!(e["n_points"].as_u64().unwrap() as usize, rt.len());
        let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
        assert_eq!(floats(&e["rt_min"]), bits(&rt), "{}", p.display());
        assert_eq!(floats(&e["tic"]), bits(&tic), "{}", p.display());
    }
    assert!(read > 0);
    // the file is not hashed
    assert!(d["provenance"]["files"]
        .as_array()
        .unwrap()
        .iter()
        .all(|f| f["sha256"] == ""));
}

#[test]
fn an_mzml_is_an_error_entry_and_the_exits_are_pinned() {
    let mzml = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../mzlab/web/esempi/HRMS-0min.mzML");
    let o = cli(&["raw", "info", mzml.to_str().unwrap(), "--tic"]);
    assert_eq!(o.status.code(), Some(1));
    assert_eq!(
        doc(&o)["files"][0]["error"]["error_key"],
        "err.file.notAccepted"
    );
    assert_eq!(
        cli(&["raw", "info", "/nonexistent/x.raw", "--tic"])
            .status
            .code(),
        Some(4)
    );
    assert_eq!(cli(&["raw", "info", "--tic"]).status.code(), Some(2));
    // --tic reads no index: the index flags with it are a usage error
    let probe = cli(&[
        "raw",
        "info",
        mzml.to_str().unwrap(),
        "--tic",
        "--probe",
        "8",
    ]);
    assert_eq!(probe.status.code(), Some(2));
}
