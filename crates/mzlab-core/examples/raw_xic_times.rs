//! Times an XIC read straight from the scans of a Thermo `.raw` (`readerxic`, `docs/agenti/xic-before-index.md`) with one reader and with
//! `--threads N` readers, against the time to build the `.mzidx` of the file, and checks that every trace is bit for bit the one of the index.
//! `cargo run --release --example raw_xic_times --features thermo -- FILE.raw [--mz M[,M...]] [--tol DA] [--level N] [--threads N] [--no-warm] [--no-index]`.
use std::fs::File;
use std::io::Cursor;
use std::path::PathBuf;
use std::time::Instant;

use mzlab_core::idxread::Index;
use mzlab_core::readers::{self, FileSet, Limits, Member, Reader};
use mzlab_core::readerxic::Ask;
use mzlab_core::readerxic_par::{Job, Warm};
use mzlab_core::routes::Routes;
use mzlab_core::{mzidx, upload};

fn arg(name: &str) -> Option<String> {
    let a: Vec<String> = std::env::args().collect();
    a.iter()
        .position(|x| x == name)
        .and_then(|i| a.get(i + 1).cloned())
}

fn flag(name: &str) -> bool {
    std::env::args().any(|x| x == name)
}

fn open(path: &str) -> mzlab_core::Result<Box<dyn Reader>> {
    let f = File::open(path)
        .map_err(|e| mzlab_core::Error::new("err.file.raw").with("detail", e.to_string()))?;
    let dim = f.metadata().map(|m| m.len()).unwrap_or(0);
    let name = std::path::Path::new(path)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let fs = FileSet {
        members: vec![Member {
            name,
            dim,
            data: Box::new(f),
            sha1: Some(String::new()),
        }],
    };
    readers::open(fs, &Limits::desktop())
}

fn main() {
    let path = std::env::args().nth(1).expect("FILE.raw");
    let mz: Vec<f64> = arg("--mz").map_or(vec![300.0, 500.0], |t| {
        t.split(',').filter_map(|x| x.parse().ok()).collect()
    });
    let tol: f64 = arg("--tol").and_then(|t| t.parse().ok()).unwrap_or(0.005);
    let level: u8 = arg("--level").and_then(|t| t.parse().ok()).unwrap_or(1);
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    let threads: usize = arg("--threads")
        .and_then(|t| t.parse().ok())
        .unwrap_or(cores);
    let ask = Ask {
        windows: mz.iter().map(|&m| (m, tol)).collect(),
        level,
        pol: None,
    };
    let warm = (!flag("--no-warm")).then(|| Warm {
        paths: vec![PathBuf::from(&path)],
    });

    let t = Instant::now();
    let mut l = open(&path).expect("open");
    let n = l.index(0).expect("index").len();
    println!(
        "open: {:.3} s, {n} scans, {:.1} MB",
        t.elapsed().as_secs_f64(),
        std::fs::metadata(&path).map_or(0.0, |m| m.len() as f64 / 1e6)
    );

    let t = Instant::now();
    mzlab_core::readerxic::Walker::new(&mut *l, 0).expect("walker");
    println!(
        "walker (levels and empty table): {:.3} s",
        t.elapsed().as_secs_f64()
    );

    let mut traces = Vec::new();
    for th in [1, threads] {
        let job = Job::new(ask.clone());
        let t = Instant::now();
        job.run(&|| open(&path), 0, th, warm.as_ref());
        let s = job.state.lock().unwrap();
        assert!(s.done, "not done: {:?}", s.error);
        println!(
            "xic from the scans, {th} reader(s): {:.3} s ({} points, hr {})",
            t.elapsed().as_secs_f64(),
            s.trace.len(),
            s.trace.hr()
        );
        traces.push(s.trace.clone());
    }
    assert!(traces[0] == traces[1], "the readers disagree");
    if flag("--no-index") {
        return;
    }
    against_index(&mut *l, &traces[1], &mz, tol, level);
}

/// Builds the index of the file and checks that its XIC of every window is the trace read from the scans, bit for bit.
fn against_index(
    l: &mut dyn Reader,
    trace: &mzlab_core::readerxic::Trace,
    mz: &[f64],
    tol: f64,
    level: u8,
) {
    let t = Instant::now();
    let mut out = Cursor::new(Vec::new());
    upload::index_reader(
        l,
        0,
        &[],
        "x.raw",
        &mut out,
        mzidx::DEFAULT_BUDGET << 4,
        &mut |_| {},
    )
    .expect("index");
    let b = out.into_inner();
    println!(
        "index: {:.3} s, {:.1} MB",
        t.elapsed().as_secs_f64(),
        b.len() as f64 / 1e6
    );
    let size = b.len() as u64;
    let mut r = Routes::new(Index::open(b, size).expect("open index"));
    let t = Instant::now();
    for (w, &m) in mz.iter().enumerate() {
        let (rt, y) = r.xic_raw(m, tol, level).expect("xic");
        let got = trace.raw(w);
        let same = |a: &[f64], b: &[f64]| {
            a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
        };
        assert!(same(&got.0, &rt), "rt differs at window {w}");
        assert!(same(&got.1, &y), "y differs at window {w}");
    }
    println!(
        "xic from the index: {:.4} s; {} traces equal bit for bit",
        t.elapsed().as_secs_f64(),
        mz.len()
    );
}
