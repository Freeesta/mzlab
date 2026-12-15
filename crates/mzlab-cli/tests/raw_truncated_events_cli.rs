//! `mzlab-cli spectrum list --json` and `mzlab-cli file info --json` on a truncated 1:1-event Thermo `.raw` (`#4932`):
//! must report the kept scans with their exact MS1/MS2 levels, filters, precursors, and high-resolution analyzer instead of scrambling `ScanEvents`.
#![allow(clippy::indexing_slicing, clippy::unwrap_used)]

use std::path::Path;
use std::process::{Command, Output};

const VERSION: u32 = 66;
const EVENT: usize = 288;
const PREAMBLE: usize = 136;
const ENTRY: usize = 88;
const B_COEF: f64 = 4.0e12;
const LOW: f64 = 100.0;
const HIGH: f64 = 1500.0;

fn put_u16(b: &mut Vec<u8>, x: u16) {
    b.extend(x.to_le_bytes());
}
fn put_u32(b: &mut Vec<u8>, x: u32) {
    b.extend(x.to_le_bytes());
}
fn put_u64(b: &mut Vec<u8>, x: u64) {
    b.extend(x.to_le_bytes());
}
fn put_f32(b: &mut Vec<u8>, x: f32) {
    b.extend(x.to_le_bytes());
}
fn put_f64(b: &mut Vec<u8>, x: f64) {
    b.extend(x.to_le_bytes());
}

fn utf16(s: &str, bytes: usize) -> Vec<u8> {
    let mut b: Vec<u8> = s.encode_utf16().flat_map(u16::to_le_bytes).collect();
    b.resize(bytes, 0);
    b
}

fn pascal(s: &str) -> Vec<u8> {
    let u: Vec<u16> = s.encode_utf16().collect();
    let mut b = (u.len() as u32).to_le_bytes().to_vec();
    b.extend(u.iter().flat_map(|x| x.to_le_bytes()));
    b
}

fn centroid_packet(cents: &[(f32, f32)], ms2: bool) -> (Vec<u8>, f64, f64, f64) {
    let n = cents.len() as u32;
    let mut b = Vec::new();
    for x in [1, 0, 1 + 2 * n, 0, 0, n + 1, 12, 0] {
        put_u32(&mut b, x);
    }
    put_f32(&mut b, LOW as f32);
    put_f32(&mut b, HIGH as f32);
    put_u32(&mut b, n);
    let (mut tic, mut bi, mut bm) = (0f64, 0f64, 0f64);
    for &(m, y) in cents {
        put_f32(&mut b, m);
        put_f32(&mut b, y);
        tic += f64::from(y);
        if f64::from(y) > bi {
            bi = f64::from(y);
            bm = f64::from(m);
        }
    }
    put_u32(&mut b, n);
    for _ in 0..n {
        put_f32(&mut b, if ms2 { 30_000.0 } else { 120_000.0 });
    }
    for k in 0..4 {
        put_f32(&mut b, 200.0 + 100.0 * k as f32);
        put_f32(&mut b, 50.0);
        put_f32(&mut b, 5.0);
    }
    (b, tic, bi, bm)
}

struct Row {
    offset: u64,
    len: u32,
    rt: f64,
    tic: f64,
    base_int: f64,
    base_mz: f64,
    precursor: Option<f64>,
    event_no: u16,
}

fn middle(data_addr: u64, rh_addr: u64) -> Vec<u8> {
    let mut b = Vec::new();
    for x in [0, 1, 0] {
        put_u32(&mut b, x);
    }
    b.extend(utf16("1", 12));
    b.extend([0u8; 40]);
    b.extend(vec![0u8; (2 + 2 + 5 + 5 + 2 + 15) * 4 + 4]);
    b.extend([0u8; 24 + 4]);
    put_u32(&mut b, 0);
    for x in [2026u16, 1, 3, 1, 10, 0, 0, 0] {
        put_u16(&mut b, x);
    }
    for x in [0, 0, 1, 0, 0, 0, 0] {
        put_u32(&mut b, x);
    }
    b.extend(vec![0u8; 760]);
    let mut region = Vec::new();
    put_u64(&mut region, data_addr);
    region.extend([0u8; 8]);
    put_u64(&mut region, rh_addr);
    region.extend([0u8; 8]);
    region.resize(1048, 0);
    b.extend(region);
    b.extend(vec![0u8; 6 * 4]);
    b
}

fn run_header(n: u32, end_time: f64, addrs: [u64; 7]) -> Vec<u8> {
    // addrs: [index, data, inst_log, error_log, trailer, params, own]
    let mut b = Vec::new();
    for x in [0, 0, 1, n, 0, 0, 0, 0, 0, 0, 0, 0] {
        put_u32(&mut b, x);
    }
    for x in [1e9, LOW, HIGH, 0.0, end_time] {
        put_f64(&mut b, x);
    }
    b.extend(vec![0u8; 56 + 88 + 40 + 320]);
    for i in 0..13 {
        if i == 6 {
            b.extend([0u8; 16]);
        }
        b.extend(vec![0u8; 520]);
    }
    for x in [0, 0, n, 0, 1, 0, 0, 0, 0, 0] {
        put_u32(&mut b, x);
    }
    for x in [
        addrs[0], addrs[1], addrs[2], addrs[3], 0, addrs[4], addrs[5],
    ] {
        put_u64(&mut b, x);
    }
    b.extend([0u8; 8]);
    put_u64(&mut b, addrs[6]);
    b.extend(vec![0u8; 96]);
    for s in [
        "Orbitrap Exploris 480",
        "Orbitrap Exploris 480",
        "SN00000",
        "4.0",
        "1.0",
    ] {
        b.extend(pascal(s));
    }
    b
}

fn file_header() -> Vec<u8> {
    let mut head = 0xa101u16.to_le_bytes().to_vec();
    head.extend(utf16("Finnigan", 18));
    head.extend([0u8; 16]);
    put_u32(&mut head, VERSION);
    head.extend(vec![0u8; 112 * 2 + 4 + 60]);
    head.extend(utf16("synthetic", 1028));
    head
}

fn write_scan_index(out: &mut Vec<u8>, rows: &[Row], keep: usize) {
    for (i, r) in rows.iter().enumerate() {
        let off = if i >= keep { 0x7fff_0000u64 } else { r.offset };
        put_u32(out, off as u32);
        put_u32(out, i as u32);
        put_u16(out, r.event_no);
        put_u16(out, 0);
        put_u32(out, i as u32 + 1);
        put_u32(out, 0);
        put_u32(out, r.len);
        let hi = r.precursor.map_or(HIGH, |p| p + 10.0);
        for x in [r.rt, r.tic, r.base_int, r.base_mz, LOW, hi] {
            put_f64(out, x);
        }
        put_u64(out, off);
        out.extend([0u8; 8]);
    }
}

fn write_scan_events(out: &mut Vec<u8>, rows: &[Row]) {
    put_u32(out, 0);
    for r in rows {
        let mut ev = vec![0u8; EVENT];
        ev[4] = 1;
        ev[5] = 0;
        ev[6] = if r.precursor.is_some() { 2 } else { 1 };
        ev[10] = u8::from(r.precursor.is_some());
        ev[11] = 3;
        ev[24] = if r.precursor.is_some() { 4 } else { 0 };
        ev[40] = 4;
        let body = &mut ev[PREAMBLE..];
        if let Some(p) = r.precursor {
            body[4..8].copy_from_slice(&1u32.to_le_bytes());
            body[8..16].copy_from_slice(&p.to_le_bytes());
            body[16..24].copy_from_slice(&1.0f64.to_le_bytes());
            body[24..32].copy_from_slice(&30.0f64.to_le_bytes());
        }
        let hi = r.precursor.map_or(HIGH, |p| p + 10.0);
        body[64..72].copy_from_slice(&LOW.to_le_bytes());
        body[72..80].copy_from_slice(&hi.to_le_bytes());
        body[80..84].copy_from_slice(&5u32.to_le_bytes());
        body[84 + 24..92 + 24].copy_from_slice(&B_COEF.to_le_bytes());
        out.extend(ev);
    }
}

/// Pure-Rust v66 Orbitrap `.raw`: 6 declared 1:1 scan events (cycle MS1, MS2, MS2) with entries `keep..6` marked past EOF.
fn build_v66_raw(keep: usize) -> Vec<u8> {
    let precs = [
        None,
        Some(310.25),
        Some(420.50),
        None,
        Some(530.75),
        Some(640.00),
    ];
    let head = file_header();
    let mid_len = middle(0, 0).len() as u64;
    let data_addr = head.len() as u64 + mid_len;
    let (mut data, mut rows) = (Vec::new(), Vec::new());
    for (k, &prec) in precs.iter().enumerate() {
        let cents = if let Some(p) = prec {
            vec![(120.0, 400.0), ((p as f32) * 0.6, 800.0)]
        } else {
            vec![(310.25, 1000.0), (420.50, 1200.0)]
        };
        let (pkt, tic, bi, bm) = centroid_packet(&cents, prec.is_some());
        let (off, len) = (data.len() as u64, pkt.len() as u32);
        data.extend(pkt);
        rows.push(Row {
            offset: off,
            len,
            rt: 0.05 * (k + 1) as f64,
            tic,
            base_int: bi,
            base_mz: bm,
            precursor: prec,
            event_no: (k % 3) as u16 + 1,
        });
    }
    let inst_log = data_addr + data.len() as u64;
    let error_log = inst_log + 4;
    let index_addr = error_log + 4;
    let rh_addr = index_addr + (ENTRY as u64) * (rows.len() as u64);
    let trailer_addr = rh_addr + run_header(6, 0.3, [0; 7]).len() as u64;
    let params_addr = trailer_addr + 4 + (EVENT as u64) * (rows.len() as u64);
    let addrs = [
        index_addr,
        data_addr,
        inst_log,
        error_log,
        trailer_addr,
        params_addr,
        rh_addr,
    ];
    let mut out = head;
    out.extend(middle(data_addr, rh_addr));
    out.extend(&data);
    out.extend([0u8; 8]);
    write_scan_index(&mut out, &rows, keep);
    out.extend(run_header(6, 0.3, addrs));
    write_scan_events(&mut out, &rows);
    out
}

fn cli(args: &[&str], at: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mzlab-cli"))
        .args(args)
        .current_dir(at)
        .output()
        .unwrap()
}

#[test]
fn cli_spectrum_list_and_file_info_preserve_events_on_truncated_raw() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    let p = d.join("trunc.raw");
    std::fs::write(&p, build_v66_raw(5)).unwrap();

    let list_out = cli(&["spectrum", "list", p.to_str().unwrap(), "--json"], d);
    assert_eq!(
        list_out.status.code(),
        Some(3), // a cut file: the answer is whole, the exit says partial
        "{}",
        String::from_utf8_lossy(&list_out.stderr)
    );
    let list: serde_json::Value = serde_json::from_slice(&list_out.stdout).unwrap();
    let scans = list["scans"].as_array().unwrap();
    assert_eq!(scans.len(), 4);
    assert_eq!(scans[0]["ms_level"], 1);
    assert_eq!(scans[1]["ms_level"], 2);
    assert_eq!(scans[1]["precursor_mz"], 310.25);
    assert_eq!(scans[2]["ms_level"], 2);
    assert_eq!(scans[2]["precursor_mz"], 420.5);
    assert_eq!(scans[3]["ms_level"], 1);
    assert!(scans[3]["precursor_mz"].is_null());

    let info_out = cli(&["file", "info", p.to_str().unwrap(), "--json"], d);
    assert_eq!(
        info_out.status.code(),
        Some(3),
        "{}",
        String::from_utf8_lossy(&info_out.stderr)
    );
    let info: serde_json::Value = serde_json::from_slice(&info_out.stdout).unwrap();
    let items = info["files"][0]["samples"][0]["items"]["items"]
        .as_array()
        .unwrap();
    assert!(items.iter().all(|it| it["hr"] == true), "{info}");
    assert!(
        items.iter().any(|it| it["info"]["scan_names"]
            .as_array()
            .is_some_and(|n| n.iter().any(|v| v == "Full ms"))),
        "{info}"
    );
    assert!(
        items.iter().any(|it| it["info"]["scan_names"]
            .as_array()
            .is_some_and(|n| n.iter().any(|v| v == "Full ms2"))),
        "{info}"
    );
}
