//! Multi-UV (`UV_VIS_1`, `UV_VIS_2`), multi-pressure (`Pump_A`, `Pump_B`), and 0-MS non-MS Thermo `.raw` files
//! through the CLI (`#4932`): `file channels --json`, `file items --no-points --json`, `trace chrom --json`,
//! `file convert --workers 1`, and `file validate --json`. Pure-Rust synthetic `.raw` only.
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

struct AnalogSpec<'a> {
    name: &'a str,
    unit: &'a str,
    stride_16: bool,
    points: &'a [(f64, f64)],
}

fn file_header_bytes() -> Vec<u8> {
    let mut head = 0xa101u16.to_le_bytes().to_vec();
    head.extend(utf16("Finnigan", 18));
    head.extend([0u8; 16]);
    put_u32(&mut head, VERSION);
    head.extend(vec![0u8; 112 * 2 + 4 + 60]);
    head.extend(utf16("synthetic", 1028));
    head
}

fn middle_bytes(data_addr: u64, addrs: &[u64]) -> Vec<u8> {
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
    for x in [0, 0, addrs.len() as u32, 0, 0, 0, 0] {
        put_u32(&mut b, x);
    }
    b.extend(vec![0u8; 760]);
    let mut region = Vec::new();
    put_u64(&mut region, data_addr);
    region.extend([0u8; 8]);
    let n_read = addrs.len().max(2);
    for k in 0..n_read {
        put_u64(&mut region, addrs.get(k).copied().unwrap_or(0));
        region.extend([0u8; 8]);
    }
    region.resize(1048, 0);
    b.extend(region);
    b.extend(vec![0u8; 6 * 4]);
    b
}

fn run_header(n: u32, t0: f64, t1: f64, ntrailer: u32, addrs: [u64; 7]) -> Vec<u8> {
    let mut b = Vec::new();
    let first = if n == 0 { 0 } else { 1 };
    for x in [0, 0, first, n, 0, 0, 0, 0, 0, 0, 0, 0] {
        put_u32(&mut b, x);
    }
    for x in [1e9, LOW, HIGH, t0, t1] {
        put_f64(&mut b, x);
    }
    b.extend(vec![0u8; 56 + 88 + 40 + 320]);
    for i in 0..13 {
        if i == 6 {
            b.extend([0u8; 16]);
        }
        b.extend(vec![0u8; 520]);
    }
    for x in [0, 0, ntrailer, 0, u32::from(ntrailer > 0), 0, 0, 0, 0, 0] {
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
    b
}

fn ms_inst_tail() -> Vec<u8> {
    let mut b = Vec::new();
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

fn analog_inst_tail(name: &str, unit: &str) -> Vec<u8> {
    let mut b = vec![0u8; 12];
    let label = if unit.is_empty() {
        name.to_string()
    } else {
        format!("{name} {unit}")
    };
    for s in [name, "Dionex", "VWD", "SN-UV1", "", "", "", "", &label] {
        b.extend(pascal(s));
    }
    b
}

fn centroid_packet(cents: &[(f32, f32)]) -> (Vec<u8>, f64, f64, f64) {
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
        put_f32(&mut b, 120_000.0);
    }
    for k in 0..4 {
        put_f32(&mut b, 200.0 + 100.0 * k as f32);
        put_f32(&mut b, 50.0);
        put_f32(&mut b, 5.0);
    }
    (b, tic, bi, bm)
}

fn build_raw(ms_scans: u32, analogs: &[AnalogSpec<'_>]) -> Vec<u8> {
    let head = file_header_bytes();
    let total_ctrls = usize::from(ms_scans > 0) + analogs.len();
    let mid_len = middle_bytes(0, &vec![0; total_ctrls]).len() as u64;
    let mut cursor = head.len() as u64 + mid_len;
    let mut ctrl_addrs = Vec::new();
    let mut body = Vec::new();

    let data_addr = if ms_scans > 0 { cursor } else { 0 };
    if ms_scans > 0 {
        let mut pkts = Vec::new();
        let mut rows = Vec::new();
        for k in 0..ms_scans {
            let cents = [
                (250.25 + k as f32, 1000.0 + 100.0 * k as f32),
                (400.5, 800.0),
            ];
            let (pkt, tic, bi, bm) = centroid_packet(&cents);
            let off = pkts.len() as u64;
            let len = pkt.len() as u32;
            pkts.extend(pkt);
            rows.push((off, len, 0.1 * f64::from(k + 1), tic, bi, bm));
        }
        let inst_log = data_addr + pkts.len() as u64;
        let error_log = inst_log + 4;
        let index_addr = error_log + 4;
        let rh_addr = index_addr + (ENTRY as u64) * u64::from(ms_scans);
        let rh_stub_len = run_header(ms_scans, 0.0, 0.3, ms_scans, [0; 7]).len() as u64;
        let tail = ms_inst_tail();
        let trailer_addr = rh_addr + rh_stub_len + tail.len() as u64;
        let params_addr = trailer_addr + 4 + (EVENT as u64) * u64::from(ms_scans);
        let rh = run_header(
            ms_scans,
            0.0,
            0.1 * f64::from(ms_scans),
            ms_scans,
            [
                index_addr,
                data_addr,
                inst_log,
                error_log,
                trailer_addr,
                params_addr,
                rh_addr,
            ],
        );

        body.extend(&pkts);
        put_u32(&mut body, 0);
        put_u32(&mut body, 0);
        for (i, &(off, len, rt, tic, bi, bm)) in rows.iter().enumerate() {
            put_u32(&mut body, off as u32);
            put_u32(&mut body, i as u32);
            put_u16(&mut body, 1);
            put_u16(&mut body, 0);
            put_u32(&mut body, i as u32 + 1);
            put_u32(&mut body, 0);
            put_u32(&mut body, len);
            for x in [rt, tic, bi, bm, LOW, HIGH] {
                put_f64(&mut body, x);
            }
            put_u64(&mut body, off);
            body.extend([0u8; 8]);
        }
        body.extend(&rh);
        body.extend(&tail);
        put_u32(&mut body, 0);
        for _ in 0..ms_scans {
            let mut ev = vec![0u8; EVENT];
            ev[4] = 1;
            ev[5] = 0;
            ev[6] = 1;
            ev[11] = 3;
            ev[40] = 4;
            let eb = &mut ev[PREAMBLE..];
            eb[64..72].copy_from_slice(&LOW.to_le_bytes());
            eb[72..80].copy_from_slice(&HIGH.to_le_bytes());
            eb[80..84].copy_from_slice(&5u32.to_le_bytes());
            eb[84 + 24..92 + 24].copy_from_slice(&B_COEF.to_le_bytes());
            body.extend(ev);
        }
        ctrl_addrs.push(rh_addr);
        cursor = params_addr;
    }

    for spec in analogs {
        let an_data_addr = cursor;
        for &(t, y) in spec.points {
            put_f64(&mut body, y);
            if spec.stride_16 {
                put_f64(&mut body, t);
            }
        }
        let rh_addr =
            an_data_addr + (spec.points.len() as u64) * if spec.stride_16 { 16 } else { 8 };
        let t0 = spec.points.first().map_or(0.0, |p| p.0);
        let t1 = spec.points.last().map_or(0.0, |p| p.0);
        let rh = run_header(
            spec.points.len() as u32,
            t0,
            t1,
            0,
            [0, an_data_addr, 0, 0, 0, 0, rh_addr],
        );
        let tail = analog_inst_tail(spec.name, spec.unit);
        body.extend(&rh);
        body.extend(&tail);
        ctrl_addrs.push(rh_addr);
        cursor = rh_addr + rh.len() as u64 + tail.len() as u64;
    }

    let mut out = head;
    out.extend(middle_bytes(data_addr, &ctrl_addrs));
    out.extend(body);
    out
}

fn cli(args: &[&str], at: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mzlab-cli"))
        .args(args)
        .current_dir(at)
        .output()
        .unwrap()
}

fn json(o: &Output) -> serde_json::Value {
    assert_eq!(
        o.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&o.stderr)
    );
    serde_json::from_slice(&o.stdout)
        .unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&o.stdout)))
}

#[test]
fn cli_exposes_multi_uv_multi_pressure_and_uv_only_raw_files() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    let multi = d.join("multi.raw");
    let uv_only = d.join("uv_only.raw");

    std::fs::write(
        &multi,
        build_raw(
            3,
            &[
                AnalogSpec {
                    name: "UV_VIS_1",
                    unit: "mAU",
                    stride_16: true,
                    points: &[(0.1, 10.0), (0.5, 42.0), (1.0, 15.0)],
                },
                AnalogSpec {
                    name: "UV_VIS_2",
                    unit: "mAU",
                    stride_16: true,
                    points: &[(0.2, 5.0), (0.6, 88.0), (1.1, 12.0)],
                },
                AnalogSpec {
                    name: "Pump_A",
                    unit: "bar",
                    stride_16: false,
                    points: &[(0.0, 210.0), (0.6, 225.0), (1.2, 215.0)],
                },
                AnalogSpec {
                    name: "Pump_B",
                    unit: "psi",
                    stride_16: false,
                    points: &[(0.0, 1450.377), (0.6, 2900.754), (1.2, 1450.377)],
                },
            ],
        ),
    )
    .unwrap();

    std::fs::write(
        &uv_only,
        build_raw(
            0,
            &[
                AnalogSpec {
                    name: "UV_VIS_1",
                    unit: "mAU",
                    stride_16: true,
                    points: &[(0.5, 11.0), (2.0, 55.0), (4.5, 13.0)],
                },
                AnalogSpec {
                    name: "UV_VIS_2",
                    unit: "mAU",
                    stride_16: true,
                    points: &[(0.5, 21.0), (2.5, 99.0), (4.5, 24.0)],
                },
            ],
        ),
    )
    .unwrap();

    let ch_multi = json(&cli(&["file", "channels", "multi.raw", "--json"], d));
    let chans = ch_multi["channels"].as_array().unwrap();
    assert!(chans
        .iter()
        .any(|c| c["id"] == "uv:twc" && c["family"] == "uv" && c["code"] == "TWC"));
    let uv2 = chans
        .iter()
        .find(|c| c["label"].as_str().is_some_and(|s| s.contains("UV_VIS_2")))
        .unwrap();
    assert_eq!(uv2["family"], "uv");
    assert_eq!(uv2["code"], "UV");
    let pump_a = chans
        .iter()
        .find(|c| c["label"].as_str().is_some_and(|s| s.contains("Pump_A")))
        .unwrap();
    let pump_b = chans
        .iter()
        .find(|c| c["label"].as_str().is_some_and(|s| s.contains("Pump_B")))
        .unwrap();
    assert_eq!(pump_a["family"], "an");
    assert_eq!(pump_b["family"], "an");

    let items_multi = json(&cli(
        &["file", "items", "multi.raw", "--no-points", "--json"],
        d,
    ));
    let analog = items_multi["items"][0]["info"]["analog"]
        .as_array()
        .unwrap();
    assert!(analog
        .iter()
        .any(|a| a["id"] == "UV_VIS_2" && a["kind"] == "pda"));
    assert!(analog
        .iter()
        .any(|a| a["id"] == "Pump_A" && a["kind"] == "pressure"));
    assert!(analog
        .iter()
        .any(|a| a["id"] == "Pump_B" && a["kind"] == "pressure"));

    let tr_uv2 = json(&cli(
        &[
            "trace",
            "chrom",
            "multi.raw",
            "--id",
            uv2["id"].as_str().unwrap(),
            "--json",
        ],
        d,
    ));
    assert_eq!(tr_uv2["schema"], "trace/1");
    assert_eq!(tr_uv2["y_unit"], "mAU");
    assert_eq!(tr_uv2["n_points"], 3);
    assert_eq!(tr_uv2["points"][1][1].as_f64().unwrap(), 88.0);

    let tr_pb = json(&cli(
        &[
            "trace",
            "chrom",
            "multi.raw",
            "--id",
            pump_b["id"].as_str().unwrap(),
            "--json",
        ],
        d,
    ));
    assert_eq!(tr_pb["schema"], "trace/1");
    assert_eq!(tr_pb["y_unit"], "bar");
    assert!((tr_pb["points"][1][1].as_f64().unwrap() - 200.0).abs() < 0.05);

    let ch_uv = json(&cli(&["file", "channels", "uv_only.raw", "--json"], d));
    assert_eq!(ch_uv["kind"]["proposed"], "uv-only");
    assert_eq!(ch_uv["kind"]["reason"], "uv_only");
    let uv_chans = ch_uv["channels"].as_array().unwrap();
    assert!(!uv_chans.iter().any(|c| c["id"] == "tic"));
    assert!(uv_chans
        .iter()
        .any(|c| c["id"] == "uv:twc" && c["family"] == "uv"));
    assert!(uv_chans.iter().any(|c| c["family"] == "uv"
        && c["code"] == "UV"
        && c["id"].as_str().is_some_and(|id| id.starts_with("an:"))));

    let items_uv = json(&cli(
        &["file", "items", "uv_only.raw", "--no-points", "--json"],
        d,
    ));
    assert_eq!(items_uv["items"][0]["info"]["kind"], "pda");
    assert_eq!(items_uv["items"][0]["info"]["rt_min"], 0.5);
    assert_eq!(items_uv["items"][0]["info"]["rt_max"], 4.5);

    let out_dir = d.join("mzml_out");
    std::fs::create_dir_all(&out_dir).unwrap();
    let _conv = json(&cli(
        &[
            "file",
            "convert",
            "uv_only.raw",
            "--workers",
            "1",
            "--out",
            out_dir.to_str().unwrap(),
            "--json",
        ],
        d,
    ));
    let mzml_path = out_dir.join("uv_only.mzML");
    let val = json(&cli(
        &["file", "validate", mzml_path.to_str().unwrap(), "--json"],
        d,
    ));
    assert_eq!(val["files"][0]["valid"], true, "{val}");
    assert_eq!(val["files"][0]["spectra"], 0, "{val}");
    assert_eq!(val["files"][0]["chromatograms"], 2, "{val}");
}
