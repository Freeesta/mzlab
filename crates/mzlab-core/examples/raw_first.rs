//! Times what a first window on a vendor file needs, with no index: opening the reader, the TIC of the file's own scan index, the first scan and scans picked
//! across the run; and, to compare, an XIC read straight from the scans. The file is read by plain positioned reads, and the reads and bytes are counted.
//! `cargo run --release --example raw_first -p mzlab-core -- FILE.raw [--xic MZ]`.
use std::cell::Cell;
use std::fs::File;
use std::rc::Rc;
use std::time::Instant;

use mzlab_core::idxread::ReadAt;
use mzlab_core::readers::{self, FileSet, Limits, Member, Reader};

struct Counted(File, Rc<Cell<(u64, u64)>>);

impl ReadAt for Counted {
    fn read_at(&mut self, off: u64, buf: &mut [u8]) -> mzlab_core::Result<()> {
        let (n, b) = self.1.get();
        self.1.set((n + 1, b + buf.len() as u64));
        std::os::unix::fs::FileExt::read_exact_at(&self.0, buf, off)
            .map_err(|_| mzlab_core::Error::new("error.badIndex"))
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let path = &a[1];
    let xic: Option<f64> = a
        .iter()
        .position(|x| x == "--xic")
        .and_then(|i| a.get(i + 1))
        .and_then(|v| v.parse().ok());
    let count = Rc::new(Cell::new((0u64, 0u64)));
    let t0 = Instant::now();
    let mut last = 0.0;
    let mut lap = |what: &str, count: &Cell<(u64, u64)>| {
        let now = t0.elapsed().as_secs_f64();
        let (n, b) = count.replace((0, 0));
        println!(
            "{what:28} {:8.4} s  (at {now:7.4} s)  reads {n:7}  MB {:8.2}",
            now - last,
            b as f64 / 1e6
        );
        last = now;
    };
    let f = File::open(path).unwrap();
    let dim = f.metadata().unwrap().len();
    let name = std::path::Path::new(path)
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    let fs = FileSet {
        members: vec![Member {
            name,
            dim,
            data: Box::new(Counted(f, count.clone())),
            sha1: None,
        }],
    };
    let mut l: Box<dyn Reader> = readers::open(fs, &Limits::desktop()).expect("open");
    lap("open reader", &count);
    let (rt, tic) = readers::tic_ms1(l.index(0).expect("index"));
    let n = l.index(0).unwrap().len();
    lap("scan index + TIC", &count);
    println!(
        "  scans {n}, TIC points {}, last RT {:.2}",
        tic.len(),
        rt.last().copied().unwrap_or(0.0)
    );
    let first = l.scan(0, 0).expect("scan");
    lap("first scan", &count);
    println!("  first scan points {}", first.mz.len());
    let _ = l.scan_header(0, 0);
    lap("first scan header", &count);
    let picks: Vec<usize> = (1..=20).map(|i| (i * 7919) % n).collect();
    let mut pts = 0;
    for k in &picks {
        pts += l.scan(0, *k).expect("scan").mz.len();
    }
    lap("20 scans across the run", &count);
    println!("  points {pts}");
    if let Some(mz) = xic {
        let tol = mz * 10e-6;
        let ms1: Vec<usize> = (0..n)
            .filter(|k| l.index(0).unwrap()[*k].livello <= 1)
            .collect();
        let mut sum = 0.0;
        for k in &ms1 {
            let s = l.scan_data(0, *k).expect("scan");
            let i = s.mz.partition_point(|x| *x < mz - tol);
            sum += s.mz[i..]
                .iter()
                .zip(&s.intensity[i..])
                .take_while(|(x, _)| **x <= mz + tol)
                .map(|(_, y)| *y as f64)
                .sum::<f64>();
        }
        lap("XIC from the scans, 1 thread", &count);
        println!("  MS1 scans {}, sum {sum:.0}", ms1.len());
    }
}
