//! Measures one text export of a synthetic table: `export_mem <rows> <files> <csv_full|quant|csv_semicolon|xlsx_rows|mztab>`.
//! Prints time, text size, peak RSS growth (VmHWM) and an FNV-1a hash of the bytes, to compare before and after a change.

use mzlab_feat::export::{self, Ctx};
use mzlab_feat::samples::propose;
use mzlab_feat::table::{Aligned, CELL_ABSENT, CELL_DETECTED, CELL_FILLED};

fn hwm_mb() -> f64 {
    let s = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let kb: f64 = s
        .lines()
        .find(|l| l.starts_with("VmHWM"))
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|v| v.parse().ok())
        .unwrap_or(0.0);
    kb / 1024.0
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (rows, files): (usize, usize) = (a[1].parse().unwrap(), a[2].parse().unwrap());
    let mut t = Aligned::with_capacity(files, rows);
    let mut x = 12345u64;
    for r in 0..rows {
        t.mz.push(100.0 + r as f64 * 0.01234567);
        t.rt.push(1.0 + (r % 1000) as f64 * 0.0123);
        for _ in 0..files {
            x = x
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let (ok, v) = (x >> 60 > 2, (x >> 11) as f64 / (1u64 << 40) as f64);
            t.area.push(if ok { v * 1e3 } else { 0.0 });
            t.height.push((v * 100.0) as f32);
            t.apex_rt.push(1.0);
            t.width.push(0.1);
            t.state.push(if !ok {
                CELL_ABSENT
            } else if x >> 58 & 1 == 0 {
                CELL_DETECTED
            } else {
                CELL_FILLED
            });
        }
    }
    let names: Vec<(String, String)> = (0..files)
        .map(|i| (format!("s{i}.mzML"), "00".repeat(32)))
        .collect();
    let s = propose(&names);
    let c = Ctx {
        table: &t,
        samples: &s,
        view: None,
        table_sha256: "ab",
        polarity: 1,
    };
    let (base, t0) = (hwm_mb(), std::time::Instant::now());
    let out = match a[3].as_str() {
        "csv_full" => export::csv_full(&c, false),
        "quant" => export::quant(&c),
        "csv_semicolon" => export::csv_semicolon(&c),
        "xlsx_rows" => export::xlsx_rows(&c),
        _ => mzlab_feat::export_mztab::mztab(&c),
    };
    let el = t0.elapsed().as_secs_f64();
    let h = out.bytes().fold(0xcbf29ce484222325u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
    });
    println!("{} {rows}x{files}: {el:.2} s, text {:.0} MB, table+ {base:.0} MB, peak {:.0} MB (+{:.0}), fnv {h:016x}", a[3], out.len() as f64 / 1e6, hwm_mb(), hwm_mb() - base);
}
