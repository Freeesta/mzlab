#![cfg(feature = "thermo")]
//! A truncated Thermo `.raw` whose `scan_index` was shortened by `kept_prefix` while its 1:1 `ScanEvents` table stays whole
//! must compare `scan_events.len()` against `declared_scans`, not the truncated `scan_index.len()` (`#4932`).
//! Otherwise `event_slot` misclassifies the file as using a compact class table and scrambles level, polarity, filter, and precursor.
#![allow(clippy::indexing_slicing, clippy::unwrap_used)]

use mzlab_core::readers::{FileSet, Limits, Member, Reader};
use mzlab_lettori_wasm::session::Sessions;
use mzlab_wasm::external::{ExternalReader, Module};
use opentfraw::RawFileReader;

mod common_thermo_hr;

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

fn set(b: Vec<u8>) -> FileSet {
    FileSet {
        members: vec![Member {
            name: "trunc.raw".into(),
            dim: b.len() as u64,
            data: Box::new(b),
            sha1: None,
        }],
    }
}

fn generate_intact_hr(tag: &str) -> Vec<u8> {
    let d = common_thermo_hr::folder(tag);
    let f = d.join("hr.raw");
    common_thermo_hr::generate(
        &f,
        &[
            "--scans",
            "12",
            "--peaks",
            "20",
            "--ms2",
            "2",
            "--ms2-peaks",
            "8",
            "--trailer",
            "30",
            "--dda",
            "--seed",
            "19",
        ],
    );
    let b = std::fs::read(&f).unwrap();
    let _ = std::fs::remove_dir_all(&d);
    b
}

fn truncate_scan_tail(
    intact: &[u8],
    idx_addr: usize,
    entry_size: usize,
    range: std::ops::Range<usize>,
) -> Vec<u8> {
    let mut trunc = intact.to_vec();
    let past_eof = (trunc.len() as u64).saturating_add(0x10_0000);
    for k in range {
        let base = idx_addr + k * entry_size;
        trunc[base..base + 4].copy_from_slice(&0x7fff_0000u32.to_le_bytes());
        let off64 = if entry_size >= 80 { base + 72 } else { base };
        trunc[off64..off64 + 8]
            .copy_from_slice(&past_eof.to_le_bytes()[..if entry_size >= 80 { 8 } else { 4 }]);
    }
    trunc
}

fn assert_reader_matches_prefix(
    label: &str,
    r: &mut dyn Reader,
    orig: &[mzlab_core::readers::ScanEntry],
    keep: usize,
) {
    let ix = r.index(0).unwrap().to_vec();
    assert_eq!(ix.len(), keep, "{label}: kept scan count");
    for k in 0..keep {
        assert_eq!(ix[k].livello, orig[k].livello, "{label} idx {k} level");
        assert_eq!(ix[k].polarita, orig[k].polarita, "{label} idx {k} pol");
        assert_eq!(ix[k].filtro, orig[k].filtro, "{label} idx {k} filter");
        assert!(
            ix[k].filtro.starts_with("FTMS"),
            "{label} {k}: {}",
            ix[k].filtro
        );
        assert_eq!(ix[k].precursore, orig[k].precursore, "{label} idx {k} prec");
        let s = r.scan(0, k).unwrap();
        assert_eq!(s.level, orig[k].livello, "{label} scan {k} level");
        assert_eq!(s.filter, orig[k].filtro, "{label} scan {k} filter");
        assert_eq!(s.precursor, orig[k].precursore, "{label} scan {k} prec");
        assert_eq!(s.polarity, orig[k].polarita, "{label} scan {k} pol");
    }
}

#[test]
fn truncated_one_to_one_events_keep_exact_level_polarity_filter_and_precursor() {
    let intact = generate_intact_hr("trunc_events");
    let intact_raw = RawFileReader::open(std::io::Cursor::new(&intact)).unwrap();
    assert_eq!(
        (
            intact_raw.num_scans,
            intact_raw.declared_scans,
            intact_raw.declared_events,
            intact_raw.scan_events.len()
        ),
        (12, 12, 12, 12)
    );

    let trunc = truncate_scan_tail(
        &intact,
        intact_raw.run_header.scan_index_addr as usize,
        88,
        6..12,
    );
    let raw = RawFileReader::open(std::io::Cursor::new(&trunc)).unwrap();
    assert_eq!(
        (
            raw.declared_scans,
            raw.declared_events,
            raw.num_scans,
            raw.scan_index.len(),
            raw.scan_events.len()
        ),
        (12, 12, 5, 5, 12)
    );
    assert!(!raw.events_by_class());
    assert!(raw.warnings.iter().any(|w| matches!(
        w,
        opentfraw::Warning::Truncated {
            scans_declared: 12,
            scans_readable: 5,
            ..
        }
    )));

    let orig_idx = mzlab_lettori::open(set(intact), &Limits::sito())
        .unwrap()
        .index(0)
        .unwrap()
        .to_vec();
    let mut native = mzlab_lettori::open(set(trunc.clone()), &Limits::sito()).unwrap();
    let mut bare = mzlab_lettori::open_bare(set(trunc.clone()), &Limits::sito()).unwrap();
    let mut sess = Sessions::default();
    let h = sess.insert(mzlab_lettori::open_bare(set(trunc), &Limits::sito()).unwrap());
    let mut ext = ExternalReader::new(ViaSession { s: sess, h }).unwrap();

    assert_reader_matches_prefix("native", native.as_mut(), &orig_idx, 5);
    assert_reader_matches_prefix("bare", bare.as_mut(), &orig_idx, 5);
    assert_reader_matches_prefix("external", &mut ext, &orig_idx, 5);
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

fn v64_header_and_middle(data_addr: u64, rh_addr: u64) -> Vec<u8> {
    let mut b = 0xa101u16.to_le_bytes().to_vec();
    b.extend(utf16("Finnigan", 18));
    b.extend([0u8; 16]);
    b.extend(64u32.to_le_bytes());
    b.extend(vec![0u8; 112 * 2 + 4 + 60]);
    b.extend(utf16("synthetic", 1028));
    for x in [0u32, 1, 0] {
        b.extend(x.to_le_bytes());
    }
    b.extend(utf16("1", 12));
    b.extend(vec![0u8; 40 + (2 + 2 + 5 + 5 + 2 + 15) * 4 + 4 + 28]);
    b.extend(0u32.to_le_bytes());
    for x in [2026u16, 1, 3, 1, 10, 0, 0, 0] {
        b.extend(x.to_le_bytes());
    }
    for x in [0u32, 0, 1, 0, 0, 0, 0] {
        b.extend(x.to_le_bytes());
    }
    b.extend(vec![0u8; 760]);
    let mut reg = Vec::new();
    for x in [data_addr, 0u64, rh_addr, 0u64] {
        reg.extend(x.to_le_bytes());
    }
    reg.resize(1032, 0);
    b.extend(reg);
    b.extend(vec![0u8; 24]);
    b
}

fn v64_run_header(n: u32, addrs: [u64; 7]) -> Vec<u8> {
    let mut b = Vec::new();
    for x in [0u32, 0, 1, n, 0, 0, 0, 0, 0, 0, 0, 0] {
        b.extend(x.to_le_bytes());
    }
    for x in [1e9f64, 100.0, 1500.0, 0.0, 0.3] {
        b.extend(x.to_le_bytes());
    }
    b.extend(vec![0u8; 56 + 88 + 40 + 320]);
    for i in 0..13 {
        if i == 6 {
            b.extend([0u8; 16]);
        }
        b.extend(vec![0u8; 520]);
    }
    for x in [0u32, 0, n, 0, 1, 0, 0, 0, 0, 0] {
        b.extend(x.to_le_bytes());
    }
    for x in [
        addrs[0], addrs[1], addrs[2], addrs[3], 0, addrs[4], addrs[5], 0, addrs[6],
    ] {
        b.extend(x.to_le_bytes());
    }
    b.extend([0u8; 96]);
    for s in ["Orbitrap Fusion", "Orbitrap Fusion", "SN64", "3.0", "1.0"] {
        b.extend(pascal(s));
    }
    b
}

fn v64_packet() -> Vec<u8> {
    let mut b = Vec::new();
    for x in [1u32, 0, 3, 0, 0, 2, 12, 0] {
        b.extend(x.to_le_bytes());
    }
    b.extend(100.0f32.to_le_bytes());
    b.extend(1500.0f32.to_le_bytes());
    b.extend(1u32.to_le_bytes());
    b.extend(300.0f32.to_le_bytes());
    b.extend(1000.0f32.to_le_bytes());
    b.extend(1u32.to_le_bytes());
    b.extend(60_000.0f32.to_le_bytes());
    for k in 0..4 {
        b.extend((200.0 + 100.0 * k as f32).to_le_bytes());
        b.extend(50.0f32.to_le_bytes());
        b.extend(5.0f32.to_le_bytes());
    }
    b
}

fn v64_described_event(ms2: bool, prec: f64, corrupt_np: bool) -> Vec<u8> {
    let mut ev = vec![0u8; 128];
    ev[4] = if ms2 { 0 } else { 1 }; // MS1 positive (+1), MS2 negative (-1)
    ev[5] = 0; // centroid
    ev[6] = if ms2 { 2 } else { 1 };
    ev[10] = u8::from(ms2);
    ev[11] = 3; // ESI
    ev[24] = if ms2 { 4 } else { 0 };
    ev[40] = 4; // FTMS
    if corrupt_np {
        ev.extend(u32::MAX.to_le_bytes());
        return ev;
    }
    ev.extend(u32::from(ms2).to_le_bytes());
    if ms2 {
        for x in [prec, 0.0, 30.0] {
            ev.extend(x.to_le_bytes());
        }
        ev.extend([0u8; 8]);
    }
    ev.extend(1u32.to_le_bytes());
    ev.extend(100.0f64.to_le_bytes());
    ev.extend(1500.0f64.to_le_bytes());
    ev.extend(0u32.to_le_bytes()); // nparam
    ev.extend(0u32.to_le_bytes()); // n_voltages
    ev.extend(0u32.to_le_bytes()); // closing word
    ev
}

fn v64_cut_events_raw() -> Vec<u8> {
    let mid_len = v64_header_and_middle(0, 0).len() as u64;
    let pkt = v64_packet();
    let (data, data_addr) = (pkt.repeat(6), mid_len);
    let (inst_log, error_log) = (
        data_addr + data.len() as u64,
        data_addr + data.len() as u64 + 4,
    );
    let index_addr = error_log + 4;
    let rh_addr = index_addr + 6 * 80;
    let trailer_addr = rh_addr + v64_run_header(6, [0; 7]).len() as u64;
    let mut ev_stream = 0u32.to_le_bytes().to_vec();
    for (k, (ms2, prec, bad)) in [
        (false, 0.0, false),
        (true, 310.25, false),
        (true, 420.50, false),
        (false, 0.0, false),
        (true, 530.75, true),
        (true, 640.0, false),
    ]
    .into_iter()
    .enumerate()
    {
        let _ = k;
        ev_stream.extend(v64_described_event(ms2, prec, bad));
    }
    ev_stream.resize(ev_stream.len().max(4 + 6 * 128 + 64), 0);
    let params_addr = trailer_addr + ev_stream.len() as u64;
    let mut out = v64_header_and_middle(data_addr, rh_addr);
    out.extend(&data);
    out.extend([0u8; 8]);
    for i in 0..6u32 {
        let off = if i >= 5 {
            0x7fff_0000u64
        } else {
            u64::from(i) * pkt.len() as u64
        };
        out.extend((off as u32).to_le_bytes());
        out.extend(i.to_le_bytes());
        // Deliberately set row_event = 1 on scan 0 so by-class misclassification would select MS2 event 1.
        out.extend((if i == 0 { 1u16 } else { 0u16 }).to_le_bytes());
        out.extend(0u16.to_le_bytes());
        out.extend((i + 1).to_le_bytes());
        out.extend(0u32.to_le_bytes());
        out.extend((pkt.len() as u32).to_le_bytes());
        for x in [
            0.05 * f64::from(i + 1),
            1000.0,
            1000.0,
            300.0,
            100.0,
            1500.0,
        ] {
            out.extend(x.to_le_bytes());
        }
        out.extend(off.to_le_bytes());
    }
    let addrs = [
        index_addr,
        data_addr,
        inst_log,
        error_log,
        trailer_addr,
        params_addr,
        rh_addr,
    ];
    out.extend(v64_run_header(6, addrs));
    out.extend(ev_stream);
    out.extend(0u32.to_le_bytes());
    out
}

#[test]
fn v64_truncated_index_and_cut_events_preserve_one_to_one_slots() {
    let raw_bytes = v64_cut_events_raw();
    let head = RawFileReader::scan_head(std::io::Cursor::new(&raw_bytes)).unwrap();
    assert_eq!(
        (head.level(0, false), head.level(1, false)),
        (Some(1), Some(2))
    );

    let raw = RawFileReader::open(std::io::Cursor::new(&raw_bytes)).unwrap();
    assert_eq!(
        (
            raw.declared_scans,
            raw.declared_events,
            raw.num_scans,
            raw.scan_events.len()
        ),
        (6, 6, 4, 4)
    );
    assert!(!raw.events_by_class());
    assert!(raw.warnings.iter().any(|w| matches!(
        w,
        opentfraw::Warning::Truncated {
            scans_declared: 6,
            scans_readable: 4,
            ..
        }
    )));
    assert!(raw.warnings.iter().any(|w| matches!(
        w,
        opentfraw::Warning::Skipped {
            stage: "ScanEvents",
            ..
        }
    )));

    let mut native = mzlab_lettori::open(set(raw_bytes.clone()), &Limits::sito()).unwrap();
    let mut bare = mzlab_lettori::open_bare(set(raw_bytes), &Limits::sito()).unwrap();
    for r in [native.as_mut(), bare.as_mut()] {
        let ix = r.index(0).unwrap().to_vec();
        assert_eq!(ix.len(), 4);
        assert_eq!(
            (ix[0].livello, ix[0].polarita, ix[0].precursore),
            (1, 1, None)
        );
        assert_eq!(
            (ix[1].livello, ix[1].polarita, ix[1].precursore),
            (2, -1, Some(310.25))
        );
        let s0 = r.scan(0, 0).unwrap();
        assert_eq!((s0.level, s0.polarity, s0.precursor), (1, 1, None));
    }
}
