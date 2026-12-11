//! The side lobes the alignment drops, end to end: a weak co-eluter 100 ppm from an ion 100 times taller is a Fourier-transform side lobe on an Orbitrap
//! file (`FTMS`, marked, dropped, counted per file in the record and on stderr) and a real ion on a time-of-flight file (`TOFMS`, kept, nothing said).
//! The page's record (`job_meta` per job, through `record_prov`) is the `prov.json` of `flow run` byte for byte. Invented values.

use super::{reports, same_record};
use crate::flow_run_tests::{fixture, flow_run, p};
use mzlab_core::mzml::Spectrum;
use mzlab_core::mzmlwrite::{Header, MzmlWriter};

const TALL: f64 = 300.1234;
const WEAK: f64 = TALL * (1.0 + 100e-6);

/// 80 MS1 scans whose filter names `analyzer`: the tall ion and its weak co-eluter with the same apex, and a second ion alone. `k` moves the apex a little.
fn mzml(analyzer: &str, k: usize) -> Vec<u8> {
    let head = Header {
        run: format!("{analyzer}{k}"),
        ..Default::default()
    };
    let mut w = MzmlWriter::new(Vec::new(), &head).unwrap();
    let n = 80;
    w.open_spectra(n).unwrap();
    for i in 0..n {
        let rt = 1.0 + 0.02 * i as f64;
        let g = |c: f64| (-0.5 * ((rt - c) / 0.08).powi(2)).exp();
        let c = 1.8 + 0.01 * k as f64;
        let peaks = [
            (150.0, 50.0),
            (TALL, 2e8 * g(c)),
            (WEAK, 2e6 * g(c)),
            (512.2468, 5e6 * g(c + 0.3)),
        ];
        let peaks: Vec<(f64, f32)> = peaks
            .iter()
            .map(|&(m, v)| (m, v.max(50.0) as f32))
            .collect();
        w.spectrum(&Spectrum {
            index: i,
            id: format!("scan={}", i + 1),
            level: 1,
            rt,
            polarity: 1,
            filter: format!("{analyzer} + c ESI Full ms [100.0000-1000.0000]"),
            mz: peaks.iter().map(|q| q.0).collect(),
            intensity: peaks.iter().map(|q| q.1).collect(),
            ..Default::default()
        })
        .unwrap();
    }
    w.close_spectra().unwrap();
    w.finish().unwrap()
}

/// `flow run` of the base chain over three files of `analyzer`: (stderr of the outcome, prov, plan, run folder).
fn run(analyzer: &str) -> (String, mzlab_core::json::Value, String, std::path::PathBuf) {
    let (dir, _) = fixture(&format!("lobe_{analyzer}"));
    for (k, n) in ["s_t000", "s_t010", "s_t030"].iter().enumerate() {
        std::fs::write(
            dir.join("data").join(format!("{n}.mzML")),
            mzml(analyzer, k),
        )
        .unwrap();
    }
    let out = dir.join("out");
    let o = flow_run(&[
        p(&dir.join("plan.json")),
        "--in",
        p(&dir.join("data")),
        "--out",
        p(&out),
    ]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let prov = mzlab_core::json::parse(&std::fs::read(out.join("prov.json")).unwrap()).unwrap();
    let plan = std::fs::read_to_string(out.join("plan.json")).unwrap();
    (o.stderr, prov, plan, out)
}

/// Whether the aligned table of the run holds a row at `mz` (3 ppm).
fn has_row(out: &std::path::Path, mz: f64) -> bool {
    let bytes = std::fs::read(out.join("ali.mzfeat")).unwrap();
    let (_, rows, _) = mzlab_feat::store::read_meta_mz_rt(&bytes).unwrap();
    rows.iter().any(|&m| (m - mz).abs() < mz * 3e-6)
}

#[test]
fn an_orbitrap_series_drops_the_side_lobe_and_says_so_per_file() {
    let (_, prov, plan, out) = run("FTMS");
    assert!(has_row(&out, TALL) && !has_row(&out, WEAK));
    for id in ["ali", "gap"] {
        let file = prov
            .get("activity")
            .and_then(|a| a.get(id))
            .and_then(|a| a.get("files"))
            .and_then(|f| f.get(""));
        let note = file
            .and_then(|f| f.get("side_lobes_dropped"))
            .map(mzlab_core::flow::value_text);
        assert_eq!(note.as_deref(), Some("[1,1,1]"), "{id}");
        // the second line of the step's progress on stderr (printed as the job ends, so it is read here from the same note)
        assert_eq!(
            crate::flow_run::lobes_line(file),
            "\n  side lobes dropped per file: 1, 1, 1 (Fourier-transform files; drop_artefacts=false keeps them)"
        );
    }
    // the page records the same counts through the meta of the job
    let page = same_record(&out, &plan, &reports(&out, &plan));
    assert!(page.contains("\"side_lobes_dropped\":[1,1,1]"), "{page}");
}

#[test]
fn a_time_of_flight_series_keeps_the_weak_co_eluter_and_says_nothing() {
    let (stderr, prov, plan, out) = run("TOFMS");
    assert!(has_row(&out, TALL) && has_row(&out, WEAK));
    let ali = prov.get("activity").and_then(|a| a.get("ali")).unwrap();
    assert!(
        ali.get("files").is_none(),
        "{}",
        mzlab_core::flow::value_text(ali)
    );
    assert!(!stderr.contains("side lobes"), "{stderr}");
    assert_eq!(crate::flow_run::lobes_line(None), "");
    same_record(&out, &plan, &reports(&out, &plan));
}
