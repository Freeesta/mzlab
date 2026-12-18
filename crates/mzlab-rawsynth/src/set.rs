//! A set of small synthetic `.raw` files, one per layout the writer knows, for the comparison with other readers (msconvert on the owner's Mac,
//! `tools/rawsynth_msconvert.py`) and for a test that opens each of them. Invented numbers; each file holds a few scans of every kind it shows.
use crate::checksum::Checksum;
use crate::event::Event;
use crate::packet::{FtPacket, Orbitrap, Profile, Window};
use crate::tsq::Raw;
use crate::writer::{Analog, IndexRow, Instrument, MsTail, RawWriter};
use std::io::Cursor;

/// One file of the set.
pub struct SetFile {
    pub name: &'static str,
    /// What the file shows, in one line.
    pub what: &'static str,
    /// The MS level of each scan of its (first) MS run.
    pub levels: Vec<u8>,
    pub bytes: Vec<u8>,
}

const LOW: f64 = 100.0;
const HIGH: f64 = 1500.0;
const CAL: Orbitrap = Orbitrap {
    a: 0.0,
    b: 4.0e12,
    c: 1.0e15,
};
const LUMOS: Instrument<'static> = Instrument::Ms([
    "Orbitrap Fusion Lumos",
    "Orbitrap Fusion Lumos",
    "SN00001",
    "3.4",
    "1.0",
]);
const ECLIPSE: Instrument<'static> = Instrument::Ms([
    "Orbitrap Eclipse",
    "Orbitrap Eclipse",
    "SN00002",
    "4.0",
    "1.0",
]);
const ASTRAL: Instrument<'static> = Instrument::Ms([
    "Orbitrap Astral",
    "Orbitrap Astral",
    "SN00003",
    "1.0",
    "1.0",
]);

/// How the scan events of a run are written.
#[derive(Clone, Copy)]
enum Events {
    V64,
    Fixed,
    Tribrid,
    Counted,
    Described,
}

/// Centroids `(m/z, intensity)` of a scan: `n` peaks from `from`, 1.25 apart.
fn centroids(from: f32, n: usize) -> Vec<(f32, f32)> {
    (0..n)
        .map(|i| (from + 1.25 * i as f32, 1000.0 + 250.0 * i as f32))
        .collect()
}

fn noise() -> Vec<[f32; 3]> {
    vec![[200.0, 50.0, 5.0], [800.0, 60.0, 6.0], [1400.0, 70.0, 7.0]]
}

fn centroided(low: f64, high: f64, peaks: Vec<(f32, f32)>) -> FtPacket {
    FtPacket {
        low: low as f32,
        high: high as f32,
        resolutions: vec![30_000.0; peaks.len()],
        centroids: peaks,
        noise: noise(),
        ..FtPacket::default()
    }
}

/// A profile full scan: three peaks of five points with their apex at an exact m/z, and the centroids at the apexes.
fn profile_scan(shift: f64) -> FtPacket {
    let grid = Profile {
        first: CAL.freq(LOW),
        step: -0.2,
        bins: 1_000_000,
        layout: 1,
        chunks: Vec::new(),
    };
    let apex = [
        212.345_678 + shift,
        456.789_012 + shift,
        987.654_321 + shift,
    ];
    let shape = vec![10.0, 400.0, 1000.0, 400.0, 10.0];
    let chunks = apex
        .iter()
        .map(|&m| grid.chunk_at(&CAL, m, 2, shape.clone()))
        .collect();
    FtPacket {
        low: LOW as f32,
        high: HIGH as f32,
        profile: Some(Profile { chunks, ..grid }),
        centroids: apex.iter().map(|&m| (m as f32, 1000.0)).collect(),
        resolutions: vec![60_000.0; 3],
        noise: noise(),
        ..FtPacket::default()
    }
}

fn full(profile: bool) -> Event {
    let mut e = Event::ftms_full(profile, LOW, HIGH, CAL.b);
    e.coefficients = CAL.coefficients();
    e
}

fn hcd(mz: f64) -> Event {
    let mut e = Event::ftms_ms2(mz, LOW, mz + 10.0, CAL.b);
    e.coefficients = CAL.coefficients();
    e.precursors[0].flag = 11;
    e
}

/// A file of one MS run of `scans`, its events written as `events`; `then` adds controllers after it.
fn run(
    version: u32,
    instrument: Instrument<'_>,
    events: Events,
    scans: &[(FtPacket, Event)],
    then: impl FnOnce(&mut RawWriter<Cursor<Vec<u8>>>),
) -> Vec<u8> {
    let mut f = RawWriter::memory(version, "synthetic");
    let mut ms = f.ms();
    let mut cycle = 0u16;
    for (k, (p, e)) in scans.iter().enumerate() {
        cycle = if e.level <= 1 { 1 } else { cycle + 1 };
        let (tic, base_intensity, base_mz) = p.stats();
        let row = IndexRow {
            rt: 0.01 * (k + 1) as f64,
            tic,
            base_intensity,
            base_mz,
            low: e.low,
            high: e.high,
            event_number: cycle,
            index_offset: None,
        };
        ms.scan(&p.bytes(), row).expect("memory");
    }
    let tail = MsTail {
        schema: &[],
        instrument,
        times: (0.01, 0.01 * scans.len() as f64),
        mass: (LOW, HIGH),
    };
    let event = |k: usize| {
        let e = &scans[k].1;
        match events {
            Events::V64 => e.v64(),
            Events::Fixed => e.v66(),
            Events::Tribrid => e.v66_tribrid(),
            Events::Counted => e.v66_counted(),
            Events::Described => e.v66_described(if e.level > 1 { "target" } else { "" }),
        }
    };
    ms.finish(&tail, event, |_| Vec::new()).expect("memory");
    then(&mut f);
    f.bytes_with(None, Checksum::Right)
}

/// Two DDA cycles: a profile full scan and two centroided HCD MS2.
fn dda() -> Vec<(FtPacket, Event)> {
    (0..2)
        .flat_map(|c| {
            let s = c as f64 * 0.5;
            [
                (profile_scan(s), full(true)),
                (
                    centroided(LOW, 466.8, centroids(150.0, 4)),
                    hcd(456.789 + s),
                ),
                (
                    centroided(LOW, 222.4, centroids(120.0, 3)),
                    hcd(212.346 + s),
                ),
            ]
        })
        .collect()
}

fn levels(scans: &[(FtPacket, Event)]) -> Vec<u8> {
    scans.iter().map(|s| s.1.level).collect()
}

fn file(
    name: &'static str,
    what: &'static str,
    scans: &[(FtPacket, Event)],
    bytes: Vec<u8>,
) -> SetFile {
    SetFile {
        name,
        what,
        levels: levels(scans),
        bytes,
    }
}

/// Every file of the set.
pub fn files() -> Vec<SetFile> {
    let mut out = Vec::new();
    let s = dda();
    out.push(file(
        "exploris_dda_v66.raw",
        "profile MS1 with peaks at exact m/z, centroided HCD MS2, fixed 288-byte events",
        &s,
        run(66, Instrument::EXPLORIS, Events::Fixed, &s, |_| ()),
    ));

    let window = |lo: f32, n: usize| Window {
        low: lo,
        high: lo + 20.0,
        centroids: centroids(lo + 1.0, n),
    };
    let first = window(300.0, 2);
    let sim = FtPacket {
        low: first.low,
        high: first.high,
        centroids: first.centroids,
        windows: vec![window(500.0, 3), window(700.0, 1)],
        resolutions: vec![70_000.0; 6],
        noise: noise(),
        ..FtPacket::default()
    };
    let wide = FtPacket {
        low: LOW as f32,
        high: 466.8,
        wide_centroids: vec![(150.123_456_789_01, 500.0), (300.987_654_321_09, 800.0)],
        resolutions: vec![30_000.0; 2],
        noise: noise(),
        ..FtPacket::default()
    };
    let empty = FtPacket {
        low: LOW as f32,
        high: 466.8,
        header_only: true,
        ..FtPacket::default()
    };
    let mut sim_event = full(false);
    (sim_event.low, sim_event.high) = (300.0, 720.0);
    let s = vec![
        (profile_scan(0.0), full(true)),
        (sim, sim_event),
        (wide, hcd(456.789)),
        (empty, hcd(456.789)),
    ];
    out.push(file(
        "exploris_variants_v66.raw",
        "SIM of three windows, f64 centroids, an MS2 with only its packet header",
        &s,
        run(66, Instrument::EXPLORIS, Events::Fixed, &s, |_| ()),
    ));

    let mut astral = hcd(456.789);
    astral.analyzer = 7;
    let s = vec![
        (profile_scan(0.0), full(true)),
        (centroided(LOW, 466.8, centroids(150.0, 5)), astral),
    ];
    out.push(file(
        "astral_v66.raw",
        "Orbitrap MS1 and an Astral (ASTMS) MS2",
        &s,
        run(66, ASTRAL, Events::Fixed, &s, |_| ()),
    ));

    let s = vec![
        (centroided(LOW, HIGH, centroids(500.0, 3)), full(false)),
        (
            centroided(135.0, 1010.0, centroids(200.0, 4)),
            Event::itms_msn(&[502.5], 135.0, 1010.0),
        ),
        (
            centroided(85.0, 650.0, centroids(150.0, 3)),
            Event::itms_msn(&[502.5, 320.5], 85.0, 650.0),
        ),
    ];
    out.push(file(
        "lumos_ms3_v66.raw",
        "ion-trap CID MS2 and MS3 chain, counted events (96 + 56 bytes per reaction)",
        &s,
        run(66, LUMOS, Events::Counted, &s, |_| ()),
    ));

    let s = vec![
        (centroided(LOW, HIGH, centroids(400.0, 3)), full(false)),
        (centroided(LOW, 412.5, centroids(150.0, 3)), hcd(402.5)),
        (centroided(LOW, 413.75, centroids(160.0, 2)), hcd(403.75)),
    ];
    out.push(file(
        "eclipse_tribrid_v66.raw",
        "tribrid events: 232-byte survey, 344-byte dependent",
        &s,
        run(66, ECLIPSE, Events::Tribrid, &s, |_| ()),
    ));

    let faims = |mut e: Event| {
        e.voltages = vec![-45.0];
        e.compensation = true;
        e
    };
    let s = vec![
        (
            centroided(LOW, HIGH, centroids(450.0, 3)),
            faims(full(false)),
        ),
        (
            centroided(LOW, 462.5, centroids(150.0, 3)),
            faims(hcd(452.5)),
        ),
        (
            centroided(LOW, HIGH, centroids(450.0, 3)),
            faims(full(false)),
        ),
    ];
    out.push(file(
        "eclipse_faims_v66.raw",
        "FAIMS compensation voltage, described events of several lengths",
        &s,
        run(66, ECLIPSE, Events::Described, &s, |_| ()),
    ));

    let s: Vec<_> = dda()
        .into_iter()
        .map(|(p, mut e)| {
            e.profile = false;
            (FtPacket { profile: None, ..p }, e)
        })
        .collect();
    out.push(file(
        "fusion_v64.raw",
        "version 64: 80-byte index entries, events as long as they hold",
        &s,
        run(64, LUMOS, Events::V64, &s, |_| ()),
    ));

    let s = dda();
    let uv: Vec<(f64, f64)> = (0..60)
        .map(|i| {
            (
                0.001 * i as f64,
                (-(i as f64 - 30.0).powi(2) / 40.0).exp() * 500.0,
            )
        })
        .collect();
    let uv2: Vec<(f64, f64)> = uv.iter().map(|&(t, y)| (t, 0.5 * y)).collect();
    let bytes = run(66, Instrument::EXPLORIS, Events::Fixed, &s, |f| {
        for (name, label, points) in [
            ("UV_VIS_1", "UV_VIS_1 mAU", &uv),
            ("UV_VIS_2", "UV_VIS_2 mAU", &uv2),
        ] {
            f.analog(&Analog {
                points,
                with_times: true,
                instrument: Instrument::analog(name, "Dionex", "DAD", "SN-UV", label),
                mass: (LOW, HIGH),
            })
            .expect("memory");
        }
    });
    out.push(file(
        "exploris_uv_v66.raw",
        "MS run and two UV (PDA) channels",
        &s,
        bytes,
    ));

    let s = dda();
    let second = s.clone();
    let bytes = run(66, Instrument::EXPLORIS, Events::Fixed, &s, |f| {
        let mut ms = f.ms();
        for (k, (p, e)) in second.iter().enumerate() {
            let (tic, base_intensity, base_mz) = p.stats();
            let row = IndexRow {
                rt: 0.01 * (k + 1) as f64,
                tic,
                base_intensity,
                base_mz,
                low: e.low,
                high: e.high,
                event_number: 1,
                index_offset: None,
            };
            ms.scan(&p.bytes(), row).expect("memory");
        }
        let tail = MsTail {
            schema: &[],
            instrument: Instrument::EXPLORIS,
            times: (0.01, 0.06),
            mass: (LOW, HIGH),
        };
        ms.finish(&tail, |k| second[k].1.v66(), |_| Vec::new())
            .expect("memory");
    });
    out.push(file(
        "exploris_two_ms_v66.raw",
        "two MS controllers",
        &s,
        bytes,
    ));

    out.push(SetFile {
        name: "tsq_v63.raw",
        what: "TSQ version 63: flat peak lists, no scan events",
        levels: Vec::new(),
        bytes: Raw::tsq(63, 8).bytes(),
    });
    out
}
