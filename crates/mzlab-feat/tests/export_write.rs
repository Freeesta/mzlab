//! The buffer writers of the text exports give the bytes of their `String` twins, and the exports make no allocation per cell.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use mzlab_feat::export::{csv_full, csv_semicolon, quant, xlsx_rows, Ctx};
use mzlab_feat::export_mztab::mztab;
use mzlab_feat::export_write::{write_fix, write_quoted, write_sig8};
use mzlab_feat::samples::propose;
use mzlab_feat::table::{Aligned, CELL_ABSENT, CELL_DETECTED, CELL_FILLED};

struct Counting;
thread_local! {
    /// Allocations of this thread only, so tests running side by side do not count each other.
    static ALLOCS: Cell<usize> = const { Cell::new(0) };
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        ALLOCS.with(|n| n.set(n.get() + 1));
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        ALLOCS.with(|n| n.set(n.get() + 1));
        unsafe { System.realloc(p, l, n) }
    }
}

#[global_allocator]
static A: Counting = Counting;

/// The `String` implementations the writers replaced, kept here as the reference.
fn sig8_ref(v: f64) -> String {
    if v == 0.0 || !v.is_finite() {
        return "0".into();
    }
    format!("{:.7e}", v)
        .parse::<f64>()
        .map_or_else(|_| "0".into(), |x| format!("{x}"))
}

fn fix_ref(v: f64, d: usize) -> String {
    let s = format!("{v:.d$}");
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        s
    }
}

fn quote_ref(s: &str, sep: char) -> String {
    if s.contains([sep, '"', '\r', '\n']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn values() -> Vec<f64> {
    let mut v = vec![
        0.0,
        -0.0,
        1.0,
        -1.0,
        1e-300,
        -1e-300,
        1e300,
        -1e300,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::MIN_POSITIVE,
        5e-324,
        f64::MAX,
        // 8- and 9-digit rounding, ties and carries
        1.23456785,
        1.234567851,
        1.23456775,
        12345678.5,
        123456789.0,
        99999999.5,
        9.9999999,
        9.99999995,
        0.123456789,
        0.000123456785,
        1234567.85,
    ];
    let mut x = 0x9E3779B97F4A7C15u64;
    for _ in 0..200_000 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        v.push(f64::from_bits(x));
        v.push((x >> 11) as f64 / (1u64 << 30) as f64);
        v.push(((x >> 40) as f64 - 8e6) * 1e-3);
    }
    v
}

#[test]
fn write_sig8_gives_the_bytes_of_sig8() {
    let mut out = String::new();
    for v in values() {
        out.clear();
        write_sig8(&mut out, v);
        assert_eq!(out, sig8_ref(v), "{v:e}");
    }
}

#[test]
fn write_fix_and_write_quoted_give_the_bytes_of_their_twins() {
    let mut out = String::from("keep");
    for v in values().into_iter().step_by(7) {
        for d in [0, 2, 4, 5] {
            out.truncate(4);
            write_fix(&mut out, v, d);
            assert_eq!(&out[4..], fix_ref(v, d), "{v:e} {d}");
        }
    }
    for s in [
        "",
        "plain",
        "a,b",
        "a;b",
        "say \"hi\"",
        "two\nlines",
        "cr\rx",
        "é;ß",
    ] {
        for sep in [',', ';'] {
            out.clear();
            write_quoted(&mut out, s, sep);
            assert_eq!(out, quote_ref(s, sep));
        }
    }
}

fn table(rows: usize, files: usize) -> Aligned {
    let mut t = Aligned::with_capacity(files, rows);
    let mut x = 7u64;
    for r in 0..rows {
        t.mz.push(100.0 + r as f64 * 0.0123);
        t.rt.push(1.0 + (r % 50) as f64 * 0.1);
        for _ in 0..files {
            x = x
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let on = x >> 60 > 2;
            t.area.push(if on { (x >> 20) as f64 / 1e6 } else { 0.0 });
            t.height.push(10.0);
            t.apex_rt.push(1.0);
            t.width.push(0.1);
            t.state.push(if !on {
                CELL_ABSENT
            } else if x >> 58 & 1 == 0 {
                CELL_DETECTED
            } else {
                CELL_FILLED
            });
        }
    }
    t
}

fn allocations(rows: usize, files: usize) -> [usize; 5] {
    let t = table(rows, files);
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
    let mut counts = [0; 5];
    let fns: [&dyn Fn() -> String; 5] = [
        &|| csv_full(&c, false),
        &|| quant(&c),
        &|| csv_semicolon(&c),
        &|| xlsx_rows(&c),
        &|| mztab(&c),
    ];
    for (i, (n, f)) in counts.iter_mut().zip(fns).enumerate() {
        let before = ALLOCS.with(Cell::get);
        let out = f();
        *n = ALLOCS.with(Cell::get) - before;
        // reserved once from the first rows: the buffer ends within 30 % of its text (mzTab reserves twice, once per table section)
        assert!(
            out.capacity() <= out.len() + out.len() * 3 / 10 + 64,
            "export {rows}x{files} #{i}: capacity {} for {} bytes",
            out.capacity(),
            out.len()
        );
    }
    counts
}

#[test]
fn exports_allocate_per_row_group_not_per_cell() {
    let (small, big) = (allocations(200, 12), allocations(4000, 12));
    for (i, (a, b)) in small.iter().zip(big).enumerate() {
        // 20 times the rows (and 20 times the cells) adds a handful of allocations at most, never one per cell
        assert!(
            b <= a + 8,
            "export {i}: {a} allocations for 200 rows, {b} for 4000"
        );
    }
}
