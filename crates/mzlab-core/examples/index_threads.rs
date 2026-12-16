//! Times the `.mzidx` of a vendor file built with its scans decoded on N threads (`mzidx_par`, INDEX-RANGES-PARALLEL), with a scratch file as the
//! desktop and the CLI build it (`mzidx_par::decoders_for`: fewer than 4 threads is the serial build); prints the time of the table with pass 1 and of the whole index, the SHA-256 of the index (the same for every N) and the peak memory of the process.
//! `cargo run --profile cli --example index_threads -p mzlab-core -- FILE.raw [--threads N] [--budget MB] [--cap MB]`; one N per launch (the peak memory is the process's).
//! The decoders go through `mzidx_par::fit_readers` as in the CLI and the desktop: `--cap` is the memory the apps give the build (default the auto budget of this machine), and the decoders printed are the ones it admits.
use std::fs::File;
use std::io::Cursor;
use std::time::Instant;

use sha2::{Digest, Sha256};

use mzlab_core::mzidx_par::{self, Par};
use mzlab_core::readers::{self, FileSet, Limits, Member, Reader};
use mzlab_core::upload;

fn open(path: &str) -> mzlab_core::Result<Box<dyn Reader>> {
    let dim = std::fs::metadata(path)
        .map_err(|_| mzlab_core::Error::new("error.badIndex"))?
        .len();
    let f = File::open(path).map_err(|_| mzlab_core::Error::new("error.badIndex"))?;
    let name = path.rsplit('/').next().unwrap_or("").to_string();
    let members = vec![Member {
        name,
        dim,
        data: Box::new(f),
        sha1: Some(String::new()),
    }];
    readers::open(FileSet { members }, &Limits::desktop())
}

fn arg(args: &[String], key: &str) -> Option<usize> {
    let i = args.iter().position(|a| a == key)?;
    args.get(i + 1)?.parse().ok()
}

/// Peak resident memory of this process (Linux), in MB.
fn peak_mb() -> f64 {
    let s = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    s.lines()
        .find_map(|l| l.strip_prefix("VmHWM:"))
        .and_then(|v| v.trim().trim_end_matches("kB").trim().parse::<f64>().ok())
        .map_or(0.0, |kb| kb / 1024.0)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let path = args
        .first()
        .expect("usage: index_threads FILE [--threads N] [--budget MB] [--cap MB]")
        .clone();
    let threads = arg(&args, "--threads").unwrap_or(1);
    let budget = arg(&args, "--budget").unwrap_or(192) << 20;
    let tmp = std::env::temp_dir().join(format!("index_threads_{}.sp", std::process::id()));
    let mut sp = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true) // never follow a planted file or link with the predictable name
        .open(&tmp)
        .expect("scratch");
    let t = Instant::now();
    let mut l = open(&path).expect("open");
    let opener = || open(&path);
    let mut par = Some(Par {
        open: &opener,
        decoders: mzidx_par::decoders_for(threads),
    });
    let cap = mzlab_core::budget::MemBudget::mb(mzlab_core::budget_auto::native_auto_mb()).cap();
    let cap = arg(&args, "--cap").map_or(cap, |mb| mb << 20);
    let _slot = mzidx_par::fit_readers(&mut par, &mut *l, 0, budget, cap, None).expect("fit");
    let decoders = par.as_ref().map_or(0, |p| p.decoders);
    let mut out = Cursor::new(Vec::new());
    let mut table = 0.0;
    let (st, _) = upload::index_reader_with(
        &mut *l,
        0,
        &mut || Ok(vec![]),
        "x.mzML",
        &mut out,
        budget,
        Some(&mut sp),
        par.as_ref(),
        &mut |_| table = t.elapsed().as_secs_f64(),
    )
    .expect("index");
    let secs = t.elapsed().as_secs_f64();
    drop(sp);
    let _ = std::fs::remove_file(&tmp);
    let sha: String = Sha256::digest(out.get_ref())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    println!(
        "threads {threads:>2} ({decoders} decoders)  table + pass 1 {table:6.3} s  index {secs:6.3} s  {:.1} MB, {} passes  peak {:.0} MB  sha256 {}",
        st.bytes as f64 / 1e6,
        st.passes,
        peak_mb(),
        &sha[..16]
    );
}
