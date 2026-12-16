//! Shared synthetic Thermo `.raw` fixture builder for multi-UV (`UV_VIS_1`, `UV_VIS_2`),
//! multi-pressure (`Pump_A`, `Pump_B`), and 0-MS non-MS controller integration tests (`#4932`).
#![allow(dead_code, clippy::indexing_slicing, clippy::unwrap_used)]

const VERSION: u32 = 66;
const EVENT: usize = 288;
const PREAMBLE: usize = 136;
const ENTRY: usize = 88;
const B_COEF: f64 = 4.0e12;
const LOW: f64 = 100.0;
const HIGH: f64 = 1500.0;

pub struct AnalogSpec<'a> {
    pub name: &'a str,
    pub unit: &'a str,
    pub stride_16: bool,
    pub points: &'a [(f64, f64)], // (time_min, value)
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

fn write_ms_controller(
    ms_scans: u32,
    data_addr: u64,
    body: &mut Vec<u8>,
    ctrl_addrs: &mut Vec<u64>,
) -> u64 {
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
    put_u32(body, 0);
    put_u32(body, 0);
    write_ms_rows_and_events(ms_scans, &rows, &rh, &tail, body);
    ctrl_addrs.push(rh_addr);
    params_addr
}

fn write_ms_rows_and_events(
    ms_scans: u32,
    rows: &[(u64, u32, f64, f64, f64, f64)],
    rh: &[u8],
    tail: &[u8],
    body: &mut Vec<u8>,
) {
    for (i, &(off, len, rt, tic, bi, bm)) in rows.iter().enumerate() {
        put_u32(body, off as u32);
        put_u32(body, i as u32);
        put_u16(body, 1);
        put_u16(body, 0);
        put_u32(body, i as u32 + 1);
        put_u32(body, 0);
        put_u32(body, len);
        for x in [rt, tic, bi, bm, LOW, HIGH] {
            put_f64(body, x);
        }
        put_u64(body, off);
        body.extend([0u8; 8]);
    }
    body.extend(rh);
    body.extend(tail);
    put_u32(body, 0);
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
}

fn write_analog_controllers(
    analogs: &[AnalogSpec<'_>],
    mut cursor: u64,
    body: &mut Vec<u8>,
    ctrl_addrs: &mut Vec<u64>,
) -> u64 {
    for spec in analogs {
        let an_data_addr = cursor;
        for &(t, y) in spec.points {
            put_f64(body, y);
            if spec.stride_16 {
                put_f64(body, t);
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
    cursor
}

pub fn build_raw(ms_scans: u32, analogs: &[AnalogSpec<'_>], corrupt_first_ctrl: bool) -> Vec<u8> {
    let head = file_header_bytes();
    let total_ctrls = usize::from(ms_scans > 0) + analogs.len() + usize::from(corrupt_first_ctrl);
    let mid_len = middle_bytes(0, &vec![0; total_ctrls]).len() as u64;
    let mut cursor = head.len() as u64 + mid_len;
    let mut ctrl_addrs = Vec::new();
    let mut body = Vec::new();

    let data_addr = if ms_scans > 0 { cursor } else { 0 };
    if ms_scans > 0 {
        cursor = write_ms_controller(ms_scans, data_addr, &mut body, &mut ctrl_addrs);
    }
    cursor = write_analog_controllers(analogs, cursor, &mut body, &mut ctrl_addrs);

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

/// An MS run whose controller comes after the analog ones, as in the instrument files where the MS run header sits near the end:
/// the file bytes and the address of the MS run header (a cut there leaves every analog header readable).
pub fn build_raw_ms_last(ms_scans: u32, analogs: &[AnalogSpec<'_>]) -> (Vec<u8>, u64) {
    let (out, addrs) = build_raw_ms_last_addrs(ms_scans, analogs);
    (out, addrs.last().copied().unwrap_or(0))
}

/// `build_raw_ms_last` with the address of every controller's run header, in file order (the MS one last).
pub fn build_raw_ms_last_addrs(ms_scans: u32, analogs: &[AnalogSpec<'_>]) -> (Vec<u8>, Vec<u64>) {
    build_raw_ms_last_listed(ms_scans, analogs, false)
}

/// `build_raw_ms_last_addrs`, with the preamble listing the MS run header first when `ms_listed_first` (the file bytes keep it last).
pub fn build_raw_ms_last_listed(
    ms_scans: u32,
    analogs: &[AnalogSpec<'_>],
    ms_listed_first: bool,
) -> (Vec<u8>, Vec<u64>) {
    let head = file_header_bytes();
    let total_ctrls = 1 + analogs.len();
    let mid_len = middle_bytes(0, &vec![0; total_ctrls]).len() as u64;
    let mut cursor = head.len() as u64 + mid_len;
    let mut ctrl_addrs = Vec::new();
    let mut body = Vec::new();
    cursor = write_analog_controllers(analogs, cursor, &mut body, &mut ctrl_addrs);
    let data_addr = cursor;
    write_ms_controller(ms_scans, data_addr, &mut body, &mut ctrl_addrs);
    let mut listed = ctrl_addrs.clone();
    if ms_listed_first {
        listed.rotate_right(1);
    }
    let mut out = head;
    out.extend(middle_bytes(data_addr, &listed));
    out.extend(body);
    (out, ctrl_addrs)
}

/// A file with two MS controllers (`first_scans` and `second_scans` scans): the reader opens the first and must say that the second is left out (`#5241`).
pub fn build_raw_two_ms(first_scans: u32, second_scans: u32) -> Vec<u8> {
    let head = file_header_bytes();
    let mid_len = middle_bytes(0, &[0, 0]).len() as u64;
    let mut cursor = head.len() as u64 + mid_len;
    let mut ctrl_addrs = Vec::new();
    let mut body = Vec::new();
    let data_addr = cursor;
    cursor = write_ms_controller(first_scans, cursor, &mut body, &mut ctrl_addrs);
    write_ms_controller(second_scans, cursor, &mut body, &mut ctrl_addrs);
    let mut out = head;
    out.extend(middle_bytes(data_addr, &ctrl_addrs));
    out.extend(body);
    out
}
