#![cfg(feature = "thermo")]
//! Multi-UV (`UV_VIS_1`, `UV_VIS_2`), multi-pressure (`Pump_A`, `Pump_B`), and 0-MS non-MS Thermo `.raw` files
//! (`#4932`): native `RawReader`, `open_bare`, `ExternalReader` + WASM `Sessions` parity, indexed mzML conversion &
//! validation, `.mzidx` + `lr::open_items` + `Channels::da` + `channels_uv::trace`. Pure-Rust synthetic `.raw` only.
#![allow(clippy::indexing_slicing, clippy::unwrap_used)]

use std::io::Cursor;

use mzlab_core::channels::Channels;
use mzlab_core::channels_uv;
use mzlab_core::idxread::Index;
use mzlab_core::lr::{self, Sample};
use mzlab_core::mzidx;
use mzlab_core::mzml::ChromKind;
use mzlab_core::mzmlhead::Mzml;
use mzlab_core::mzmlwrite::Options;
use mzlab_core::readers::{FileSet, Limits, Member, Reader};
use mzlab_core::readers_mzml::{self, Conversion};
use mzlab_core::upload;
use mzlab_lettori_wasm::session::Sessions;
use mzlab_wasm::external::{ExternalReader, Module};
use opentfraw::RawFileReader;

const VERSION: u32 = 66;
const EVENT: usize = 288;
const PREAMBLE: usize = 136;
const ENTRY: usize = 88;
const B_COEF: f64 = 4.0e12;
const LOW: f64 = 100.0;
const HIGH: f64 = 1500.0;

struct ViaSession {
    s: Sessions,
    h: u32,
}

#[rustfmt::skip]
impl Module for ViaSession {
    fn samples(&mut self) -> mzlab_core::Result<String> { self.s.samples(self.h) }
    fn protocol(&mut self) -> mzlab_core::Result<u32> { Ok(mzlab_core::transport::PROTOCOLLO) }
    fn index(&mut self, c: usize) -> mzlab_core::Result<Vec<u8>> { self.s.index(self.h, c) }
    fn scan(&mut self, c: usize, k: usize) -> mzlab_core::Result<Vec<u8>> { self.s.scan(self.h, c, k) }
    fn scan_extra(&mut self, c: usize, k: usize) -> mzlab_core::Result<Vec<u8>> { self.s.scan_extra(self.h, c, k) }
    fn row_extra(&mut self, c: usize, k: usize) -> mzlab_core::Result<Vec<u8>> { self.s.row_extra(self.h, c, k) }
    fn scan_header(&mut self, c: usize, k: usize) -> mzlab_core::Result<String> { self.s.scan_header(self.h, c, k) }
    fn chromatograms(&mut self, c: usize) -> mzlab_core::Result<String> { self.s.chromatograms(self.h, c) }
    fn chromatogram(&mut self, c: usize, id: &str) -> mzlab_core::Result<String> { self.s.chromatogram(self.h, c, id) }
    fn method(&mut self, c: usize) -> mzlab_core::Result<String> { self.s.method(self.h, c) }
    fn file_header(&mut self, c: usize) -> mzlab_core::Result<String> { self.s.file_header(self.h, c) }
}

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
    points: &'a [(f64, f64)], // (time_min, value)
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
    // addrs: [index, data, inst_log, error_log, trailer, params, own]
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
    for (i, s) in [name, "Dionex", "VWD", "SN-UV1", "", "", "", "", &label]
        .into_iter()
        .enumerate()
    {
        let _ = i;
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

fn build_raw(ms_scans: u32, analogs: &[AnalogSpec<'_>], corrupt_first_ctrl: bool) -> Vec<u8> {
    let head = file_header_bytes();
    let total_ctrls = usize::from(ms_scans > 0) + analogs.len() + usize::from(corrupt_first_ctrl);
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
        put_u32(&mut body, 0); // inst_log empty schema
        put_u32(&mut body, 0); // error_log empty schema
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
            ev[4] = 1; // positive
            ev[5] = 0; // centroid
            ev[6] = 1; // MS1
            ev[11] = 3; // ESI
            ev[40] = 4; // FTMS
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

    if corrupt_first_ctrl {
        ctrl_addrs.insert(0, cursor);
        // Short 16-byte truncated block at EOF triggers RunHeader cut_check -> Warning::Skipped.
        body.extend([0u8; 16]);
    }

    let mut out = head;
    out.extend(middle_bytes(data_addr, &ctrl_addrs));
    out.extend(body);
    out
}

fn set(name: &str, b: Vec<u8>) -> FileSet {
    FileSet {
        members: vec![Member {
            name: name.into(),
            dim: b.len() as u64,
            data: Box::new(b),
            sha1: None,
        }],
    }
}

fn open_ext(name: &str, b: Vec<u8>) -> Box<dyn Reader> {
    let mut sess = Sessions::default();
    let h = sess.insert(mzlab_lettori::open_bare(set(name, b), &Limits::sito()).unwrap());
    Box::new(ExternalReader::new(ViaSession { s: sess, h }).unwrap())
}

fn check_parity(name: &str, raw: &[u8]) {
    let mut nat = mzlab_lettori::open(set(name, raw.to_vec()), &Limits::sito()).unwrap();
    let mut bare = mzlab_lettori::open_bare(set(name, raw.to_vec()), &Limits::sito()).unwrap();
    let mut ext = open_ext(name, raw.to_vec());
    let list_n = nat.chromatograms(0).unwrap();
    assert_eq!(list_n, bare.chromatograms(0).unwrap());
    assert_eq!(list_n, ext.chromatograms(0).unwrap());
    for c in &list_n {
        let tn = nat.chromatogram(0, &c.id).unwrap();
        let tb = bare.chromatogram(0, &c.id).unwrap();
        let te = ext.chromatogram(0, &c.id).unwrap();
        assert_eq!(tn.kind, tb.kind, "{}", c.id);
        assert_eq!(tn.kind, te.kind, "{}", c.id);
        assert_eq!(tn.unit, tb.unit, "{}", c.id);
        assert_eq!(tn.unit, te.unit, "{}", c.id);
        assert_eq!(tn.time, tb.time, "{}", c.id);
        assert_eq!(tn.time, te.time, "{}", c.id);
        assert_eq!(tn.intensity, tb.intensity, "{}", c.id);
        assert_eq!(tn.intensity, te.intensity, "{}", c.id);
    }
}

fn open_channels_and_items(
    name: &str,
    raw: &[u8],
) -> (
    serde_json::Value,
    serde_json::Value,
    Vec<mzlab_core::mzmlhead::Chrom>,
    Mzml<Vec<u8>>,
) {
    let mut fs = set(name, raw.to_vec());
    let members = upload::impronte(&mut fs).unwrap();
    let mut r = mzlab_lettori::open(fs, &Limits::desktop()).unwrap();
    let prep = upload::prepare_reader(&mut *r, 0, &members, name).unwrap();
    let mut idx_cur = Cursor::new(Vec::new());
    mzidx::build_reader(&prep.table, &mut *r, 0, &mut idx_cur, 16 << 20).unwrap();
    let idx_bytes = idx_cur.into_inner();
    let mut idx = Index::open(idx_bytes.clone(), idx_bytes.len() as u64).unwrap();
    let shell = readers_mzml::guscio(&mut *r, 0).unwrap();
    let shell_len = shell.len() as u64;
    let mut mz = Mzml::new(shell, shell_len);
    let items = lr::open_items(&mut idx, &mut mz, name, &Sample::default()).unwrap();
    assert_eq!(items.len(), 1);
    let item_info: serde_json::Value = serde_json::from_str(&items[0].info).unwrap();
    let end = idx.scans.last().map_or(0, |s| s.end);
    let chroms = idx.layout.chromatograms(&mut mz, end).unwrap();
    let facts = idx
        .layout
        .facts(&mut mz, end, chroms.len() as i64, idx.scans.is_empty())
        .unwrap();
    let ch = Channels::da(&idx.scans, &chroms, &facts, name);
    let ch_json: serde_json::Value = serde_json::from_str(&ch.json()).unwrap();
    (item_info, ch_json, chroms.to_vec(), mz)
}

#[test]
fn multi_uv_and_multi_pressure_with_ms_native_and_external_parity() {
    let raw = build_raw(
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
        false,
    );
    check_parity("multi.raw", &raw);

    let mut nat = mzlab_lettori::open(set("multi.raw", raw.clone()), &Limits::sito()).unwrap();
    let entries = nat.chromatograms(0).unwrap();
    let ids: Vec<&str> = entries.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(ids, ["TIC", "UV_VIS_1", "UV_VIS_2", "Pump_A", "Pump_B"]);
    assert_eq!(entries[1].tipo, ChromKind::Pda);
    assert_eq!(entries[2].tipo, ChromKind::Pda);
    assert_eq!(entries[3].tipo, ChromKind::Pressure);
    assert_eq!(entries[4].tipo, ChromKind::Pressure);
    let pump_a = nat.chromatogram(0, "Pump_A").unwrap();
    assert_eq!(pump_a.unit, "pascal");
    assert!((pump_a.intensity[0] - 2.1e7).abs() < 1.0);

    let xml = Conversion {
        steps: Some(&[]),
        opz: Options {
            thread: 1,
            ..Options::default()
        },
        ..Conversion::default()
    }
    .write(&mut *nat, 0, Vec::new(), &mut |_, _| {})
    .unwrap();
    mzlab_core::mzml_validate::check_written(&xml[..]).unwrap();

    let (info, ch_json, chroms, mut mz) = open_channels_and_items("multi.raw", &raw);
    let analog_items = info["analog"].as_array().unwrap();
    assert!(analog_items
        .iter()
        .any(|a| a["id"] == "UV_VIS_2" && a["kind"] == "pda"));
    assert!(analog_items
        .iter()
        .any(|a| a["id"] == "Pump_A" && a["kind"] == "pressure"));
    assert!(analog_items
        .iter()
        .any(|a| a["id"] == "Pump_B" && a["kind"] == "pressure"));

    let chans = ch_json["channels"].as_array().unwrap();
    let uv1 = chans.iter().find(|c| c["id"] == "uv:twc").unwrap();
    assert_eq!(uv1["family"], "uv");
    assert_eq!(uv1["code"], "TWC");

    let uv2_id = chans
        .iter()
        .find(|c| c["label"].as_str().is_some_and(|s| s.contains("UV_VIS_2")))
        .unwrap();
    assert_eq!(uv2_id["family"], "uv");
    assert_eq!(uv2_id["code"], "UV");

    let pa = chans
        .iter()
        .find(|c| c["label"].as_str().is_some_and(|s| s.contains("Pump_A")))
        .unwrap();
    let pb = chans
        .iter()
        .find(|c| c["label"].as_str().is_some_and(|s| s.contains("Pump_B")))
        .unwrap();
    assert_eq!(pa["family"], "an");
    assert_eq!(pb["family"], "an");

    let twc_trace: serde_json::Value =
        serde_json::from_str(&channels_uv::trace(&mut mz, &chroms, "uv:twc", 500).unwrap())
            .unwrap();
    let nums = |v: &serde_json::Value| -> Vec<f64> {
        v["y"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_f64().unwrap())
            .collect()
    };
    assert_eq!(nums(&twc_trace), [10.0, 42.0, 15.0]);

    let uv2_trace: serde_json::Value = serde_json::from_str(
        &channels_uv::trace(&mut mz, &chroms, uv2_id["id"].as_str().unwrap(), 500).unwrap(),
    )
    .unwrap();
    assert_eq!(uv2_trace["unit"], "mAU");
    assert_eq!(nums(&uv2_trace), [5.0, 88.0, 12.0]);

    let pb_trace: serde_json::Value = serde_json::from_str(
        &channels_uv::trace(&mut mz, &chroms, pb["id"].as_str().unwrap(), 500).unwrap(),
    )
    .unwrap();
    assert_eq!(pb_trace["unit"], "bar");
    assert!((pb_trace["y"][1].as_f64().unwrap() - 200.0).abs() < 0.05);
}

#[test]
fn uv_only_zero_ms_raw_opens_converts_and_exposes_all_uv_channels() {
    // Also place one corrupt non-MS controller first to verify Warning::Skipped is still preserved.
    let raw = build_raw(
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
        true,
    );
    let parsed = RawFileReader::open(Cursor::new(&raw)).unwrap();
    assert_eq!(parsed.num_scans, 0);
    assert!(parsed.warnings.iter().any(|w| matches!(
        w,
        opentfraw::Warning::Skipped {
            stage: "RunHeader",
            ..
        }
    )));

    check_parity("uv_only.raw", &raw);
    let mut nat = mzlab_lettori::open(set("uv_only.raw", raw.clone()), &Limits::sito()).unwrap();
    let entries = nat.chromatograms(0).unwrap();
    assert_eq!(
        entries.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(),
        ["UV_VIS_1", "UV_VIS_2"]
    );
    assert!(nat.index(0).unwrap().is_empty());

    let xml = Conversion {
        steps: Some(&[]),
        opz: Options {
            thread: 1,
            ..Options::default()
        },
        ..Conversion::default()
    }
    .write(&mut *nat, 0, Vec::new(), &mut |_, _| {})
    .unwrap();
    mzlab_core::mzml_validate::check_written(&xml[..]).unwrap();
    let report = mzlab_core::mzml_validate::validate(&xml[..]).unwrap();
    assert_eq!((report.spectra, report.chromatograms), (0, 2));

    let (info, ch_json, chroms, mut mz) = open_channels_and_items("uv_only.raw", &raw);
    assert_eq!(info["kind"], "pda");
    assert_eq!(info["rt_min"], 0.5);
    assert_eq!(info["rt_max"], 4.5);
    assert_eq!(ch_json["kind"]["proposed"], "uv-only");
    assert_eq!(ch_json["kind"]["reason"], "uv_only");

    let chans = ch_json["channels"].as_array().unwrap();
    assert!(!chans.iter().any(|c| c["id"] == "tic"));
    assert!(chans
        .iter()
        .any(|c| c["id"] == "uv:twc" && c["family"] == "uv"));
    let uv2 = chans
        .iter()
        .find(|c| c["id"] == "an:1" && c["family"] == "uv" && c["code"] == "UV")
        .unwrap();
    let uv2_trace: serde_json::Value = serde_json::from_str(
        &channels_uv::trace(&mut mz, &chroms, uv2["id"].as_str().unwrap(), 500).unwrap(),
    )
    .unwrap();
    let y: Vec<f64> = uv2_trace["y"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_f64().unwrap())
        .collect();
    assert_eq!(y, [21.0, 99.0, 24.0]);
}

#[test]
fn analog_only_zero_ms_raw_opens_and_exposes_pressure_and_temp() {
    let raw = build_raw(
        0,
        &[
            AnalogSpec {
                name: "Pump_A",
                unit: "bar",
                stride_16: false,
                points: &[(0.2, 180.0), (1.2, 240.0), (2.2, 190.0)],
            },
            AnalogSpec {
                name: "Column_Oven",
                unit: "C",
                stride_16: true,
                points: &[(0.2, 39.8), (1.2, 40.0), (2.2, 40.2)],
            },
        ],
        false,
    );
    let parsed = RawFileReader::open(Cursor::new(&raw)).unwrap();
    assert_eq!(parsed.num_scans, 0);
    check_parity("analog_only.raw", &raw);

    let mut nat =
        mzlab_lettori::open(set("analog_only.raw", raw.clone()), &Limits::sito()).unwrap();
    let entries = nat.chromatograms(0).unwrap();
    assert_eq!(
        entries.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(),
        ["Pump_A", "Column_Oven"]
    );
    assert_eq!(entries[0].tipo, ChromKind::Pressure);
    assert_eq!(entries[1].tipo, ChromKind::Analog);

    let xml = Conversion {
        steps: Some(&[]),
        opz: Options {
            thread: 1,
            ..Options::default()
        },
        ..Conversion::default()
    }
    .write(&mut *nat, 0, Vec::new(), &mut |_, _| {})
    .unwrap();
    mzlab_core::mzml_validate::check_written(&xml[..]).unwrap();

    let (info, ch_json, chroms, mut mz) = open_channels_and_items("analog_only.raw", &raw);
    assert_eq!(info["kind"], "analog");
    assert_eq!(info["rt_min"], 0.2);
    assert_eq!(info["rt_max"], 2.2);
    assert_eq!(ch_json["kind"]["proposed"], "mixed");
    assert_eq!(ch_json["kind"]["reason"], "analog_only");

    let nums = |v: &serde_json::Value| -> Vec<f64> {
        v["y"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_f64().unwrap())
            .collect()
    };
    let pa: serde_json::Value =
        serde_json::from_str(&channels_uv::trace(&mut mz, &chroms, "an:0", 500).unwrap()).unwrap();
    assert_eq!(pa["unit"], "bar");
    assert_eq!(nums(&pa), [180.0, 240.0, 190.0]);

    let oven: serde_json::Value =
        serde_json::from_str(&channels_uv::trace(&mut mz, &chroms, "an:1", 500).unwrap()).unwrap();
    assert_eq!(oven["unit"], "C");
    assert_eq!(nums(&oven), [39.8, 40.0, 40.2]);
}
