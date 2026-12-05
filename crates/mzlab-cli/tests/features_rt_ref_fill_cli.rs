//! `mzlab-cli features --rt-ref` on four synthetic runs, the last two 0.55 min late (above the 0.5 min spread of the RT map anchors): the gap of
//! the last run is filled at that run's own RT (the window is the row RT plus the file's shift), the RT range of every row holds its RT (both in the
//! reference frame), and without the flag the table is the one of before.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

#[path = "../../mzlab-feat/tests/common_quant/mod.rs"]
#[allow(dead_code)]
mod common_quant;
use common_quant::{mzml, Ion};

/// The ion the last run shows under the minimum height only.
const WEAK: f64 = 520.4;
const LATE: [f64; 4] = [0.0, 0.0, 0.55, 0.55];

/// The internal reference (m/z 400.0 at 2.0 min), three other strong ions and `WEAK`, all `late` min later.
fn ions(k: usize, late: f64) -> Vec<Ion> {
    let mut v: Vec<Ion> = [(400.0, 2.0), (250.1, 4.0), (310.2, 6.0), (455.3, 7.5)]
        .iter()
        .map(|&(mz, rt)| Ion(mz, rt + late, 5e6, 0.05))
        .collect();
    let h = if k == LATE.len() - 1 { 6500.0 } else { 5e6 };
    v.push(Ion(WEAK, 5.0 + late, h, 0.09));
    v
}

fn series() -> PathBuf {
    let d = std::env::temp_dir().join(format!("mzlab_feat_rtref_fill_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    for (k, late) in LATE.into_iter().enumerate() {
        let f = d.join(format!("run_{}.mzML", k + 1));
        std::fs::write(f, mzml(&ions(k, late), k as u64 + 1)).unwrap();
    }
    d
}

fn run(d: &Path, extra: &[&str]) -> Output {
    let mut a = vec![
        "features",
        "run_1.mzML",
        "run_2.mzML",
        "run_3.mzML",
        "run_4.mzML",
    ];
    a.extend_from_slice(extra);
    Command::new(env!("CARGO_BIN_EXE_mzlab-cli"))
        .args(a)
        .current_dir(d)
        .output()
        .unwrap()
}

/// The data rows of the CSV, split at the commas.
fn rows(out: &Output) -> Vec<Vec<String>> {
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .skip(1)
        .map(|l| l.split(',').map(str::to_string).collect())
        .collect()
}

fn num(c: &str) -> f64 {
    c.parse().unwrap()
}

/// The rows of `WEAK` (m/z column within 0.01).
fn weak_rows(t: &[Vec<String>]) -> Vec<&Vec<String>> {
    t.iter()
        .filter(|r| (num(&r[1]) - WEAK).abs() < 0.01)
        .collect()
}

#[test]
fn rt_ref_fills_the_late_gap_at_the_files_own_rt_and_keeps_the_rt_in_its_range() {
    let d = series();
    let off = rows(&run(&d, &[]));
    let on = rows(&run(&d, &["--rt-ref", "400.0@2.0:0.6"]));
    // columns: id, mz, rt, rt_range:min, rt_range:max, charge, then area, height, state of each run; run 4 is the last triple
    let (area4, state4) = (6 + 3 * 3, 6 + 3 * 3 + 2);
    // without the reference the late runs make their own row, where run 4 is filled at its own RT
    let late_off = weak_rows(&off)
        .into_iter()
        .find(|r| (num(&r[2]) - 5.55).abs() < 0.01)
        .expect("the late row without the reference");
    assert_eq!(late_off[state4], "FILLED", "{late_off:?}");
    // with it one row, in the reference frame; its cell of run 4 is filled with the same peak, 0.55 min after the row RT
    let w = weak_rows(&on);
    assert_eq!(w.len(), 1, "{on:?}");
    assert_eq!(num(&w[0][2]), 5.0, "{:?}", w[0]);
    assert_eq!(w[0][state4], "FILLED", "{:?}", w[0]);
    assert_eq!(w[0][area4], late_off[area4], "{:?}", w[0]);
    assert_eq!(on.len(), 5, "{on:?}");
    for r in &on {
        let (rt, lo, hi) = (num(&r[2]), num(&r[3]), num(&r[4]));
        assert!(
            lo <= rt && rt <= hi,
            "the range of the row holds its RT: {r:?}"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}
