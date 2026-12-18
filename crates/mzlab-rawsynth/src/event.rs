//! A scan event, in every layout the reader knows. Version 64: a preamble of 128 bytes and a body as long as what it holds. Version 66: a preamble
//! of 136 bytes and one of four bodies, chosen per table: fixed (152 bytes, 288 in all), tribrid (96 bytes for a survey scan, 208 for a dependent
//! one), counted (96 bytes and 56 more per reaction, for MSn chains) or described (as long as what it holds, with voltages and a name).
use crate::bytes::{put_f64, put_u32};

const PREAMBLE: usize = 136;
/// Bytes of the preamble of a version 64 scan event.
pub const PREAMBLE_V64: usize = 128;
/// Bytes of a version 66 scan event of the fixed layout.
pub const EVENT_LEN: usize = 288;
/// Bytes a reaction takes in a counted or described version 66 event: its 32-byte record and 24 zero bytes.
const SLOT: usize = 56;

/// One step of the precursor chain of a dependent scan.
#[derive(Clone, Copy, Debug)]
pub struct Precursor {
    pub mz: f64,
    pub width: f64,
    pub energy: f64,
    /// The activation word of the reaction: bit 0 says the energy is set, the rest is the activation type (1 = CID, 11 = HCD); 0 leaves the
    /// activation to the preamble.
    pub flag: u32,
}

/// What a scan event says.
#[derive(Clone, Debug)]
pub struct Event {
    pub positive: bool,
    pub profile: bool,
    pub level: u8,
    pub dependent: bool,
    /// Byte 11 (3 = ESI).
    pub ionization: u8,
    /// Byte 24 (4 = CID or HCD).
    pub activation: u8,
    /// Byte 40 (0 = ITMS, 4 = FTMS, 7 = ASTMS).
    pub analyzer: u8,
    /// The precursor chain, first step first: one for an MS2, two for an MS3.
    pub precursors: Vec<Precursor>,
    pub low: f64,
    pub high: f64,
    /// The mass calibration (Orbitrap: 5 coefficients, m/z = B / f² with B the fourth).
    pub coefficients: Vec<f64>,
    /// The source voltages (source fragmentation, then FAIMS compensation); not written by the fixed version 66 layout.
    pub voltages: Vec<f64>,
    /// Source fragmentation (byte 8), turbo scan rate (byte 9) and FAIMS compensation (byte 122) on: a real event writes 0 for on, 1 for off.
    pub source_fragmentation: bool,
    pub turbo: bool,
    pub compensation: bool,
}

impl Event {
    /// An Orbitrap full scan, positive ESI, calibrated with `m/z = b / f²`.
    pub fn ftms_full(profile: bool, low: f64, high: f64, b: f64) -> Self {
        Self {
            positive: true,
            profile,
            level: 1,
            dependent: false,
            ionization: 3,
            activation: 0,
            analyzer: 4,
            precursors: Vec::new(),
            low,
            high,
            coefficients: vec![0.0, 0.0, 0.0, b, 0.0],
            voltages: Vec::new(),
            source_fragmentation: false,
            turbo: false,
            compensation: false,
        }
    }

    /// An Orbitrap HCD MS2 of `mz` (width 1, energy 30), centroided.
    pub fn ftms_ms2(mz: f64, low: f64, high: f64, b: f64) -> Self {
        Self {
            level: 2,
            dependent: true,
            activation: 4,
            precursors: vec![Precursor {
                mz,
                width: 1.0,
                energy: 30.0,
                flag: 0,
            }],
            ..Self::ftms_full(false, low, high, b)
        }
    }

    /// An ion-trap CID scan of the precursor chain `chain` (MS2 for one m/z, MS3 for two; width 2, energy 35), centroided, without a calibration.
    pub fn itms_msn(chain: &[f64], low: f64, high: f64) -> Self {
        Self {
            level: chain.len() as u8 + 1,
            dependent: true,
            activation: 4,
            analyzer: 0,
            precursors: chain
                .iter()
                .map(|&mz| Precursor {
                    mz,
                    width: 2.0,
                    energy: 35.0,
                    flag: 1,
                })
                .collect(),
            coefficients: Vec::new(),
            ..Self::ftms_full(false, low, high, 0.0)
        }
    }

    /// The preamble bytes the reader reads, in a preamble of `len` bytes.
    fn preamble(&self, len: usize) -> Vec<u8> {
        let mut p = vec![0u8; len];
        p[4] = u8::from(self.positive);
        p[5] = u8::from(self.profile);
        p[6] = self.level;
        p[8] = u8::from(!self.source_fragmentation);
        p[9] = u8::from(!self.turbo);
        p[10] = u8::from(self.dependent);
        p[11] = self.ionization;
        p[24] = self.activation;
        p[40] = self.analyzer;
        p[122] = u8::from(!self.compensation);
        p
    }

    /// The 32-byte record of a reaction, then `pad` zero bytes.
    fn reaction(p: &Precursor, pad: usize) -> Vec<u8> {
        let mut b = Vec::with_capacity(32 + pad);
        for x in [p.mz, p.width, p.energy] {
            put_f64(&mut b, x);
        }
        put_u32(&mut b, p.flag);
        put_u32(&mut b, 0);
        b.resize(32 + pad, 0);
        b
    }

    /// The scan window, the counted calibration and the counted voltages, as every layout but the fixed one ends.
    fn window_and_lists(&self) -> Vec<u8> {
        let mut b = Vec::new();
        put_f64(&mut b, self.low);
        put_f64(&mut b, self.high);
        put_u32(&mut b, self.coefficients.len() as u32);
        for x in &self.coefficients {
            put_f64(&mut b, *x);
        }
        put_u32(&mut b, self.voltages.len() as u32);
        for x in &self.voltages {
            put_f64(&mut b, *x);
        }
        b
    }

    /// The version 64 bytes: preamble, precursors, one mass range, the calibration, the voltages, a closing word.
    pub fn v64(&self) -> Vec<u8> {
        let mut b = self.preamble(PREAMBLE_V64);
        put_u32(&mut b, self.precursors.len() as u32);
        for p in &self.precursors {
            b.extend(Self::reaction(p, 0));
        }
        put_u32(&mut b, 1);
        b.extend(self.window_and_lists());
        put_u32(&mut b, 0);
        b
    }

    /// The 288 bytes of the fixed version 66 layout (at most one precursor, no voltages).
    pub fn v66(&self) -> Vec<u8> {
        assert!(
            self.precursors.len() <= 1,
            "the fixed layout holds one reaction"
        );
        let mut p = self.preamble(EVENT_LEN);
        let body = &mut p[PREAMBLE..];
        if let Some(pr) = self.precursors.first() {
            body[4..8].copy_from_slice(&1u32.to_le_bytes());
            body[8..40].copy_from_slice(&Self::reaction(pr, 0));
        }
        body[64..72].copy_from_slice(&self.low.to_le_bytes());
        body[72..80].copy_from_slice(&self.high.to_le_bytes());
        let mut c = Vec::new();
        put_u32(&mut c, self.coefficients.len() as u32);
        for x in &self.coefficients {
            c.extend(x.to_le_bytes());
        }
        assert!(80 + c.len() <= body.len(), "too many coefficients");
        body[80..80 + c.len()].copy_from_slice(&c);
        p
    }

    /// A tribrid version 66 event: 232 bytes for a survey scan (window at body byte 8), 344 for a dependent one (reaction count at 0, 32-byte
    /// records from 4, window at 120). An independent MSn scan has a layout of its own that is not written.
    pub fn v66_tribrid(&self) -> Vec<u8> {
        let survey = self.level <= 1 && !self.dependent;
        assert!(survey || self.dependent, "independent MSn not written");
        let (len, window) = if survey { (96, 8) } else { (208, 120) };
        let mut body = vec![0u8; window];
        if !survey {
            assert!(
                4 + 32 * self.precursors.len() <= window,
                "too many reactions"
            );
            body[0..4].copy_from_slice(&(self.precursors.len() as u32).to_le_bytes());
            for (i, p) in self.precursors.iter().enumerate() {
                body[4 + 32 * i..36 + 32 * i].copy_from_slice(&Self::reaction(p, 0));
            }
        }
        body.extend(self.window_and_lists());
        assert!(body.len() <= len, "too many coefficients and voltages");
        body.resize(len, 0);
        let mut b = self.preamble(PREAMBLE);
        b.extend(body);
        b
    }

    /// A counted version 66 event (MSn chains): the reaction count opens a body of 96 bytes and 56 more per reaction; the window follows the
    /// reactions after 4 zero bytes.
    pub fn v66_counted(&self) -> Vec<u8> {
        let n = self.precursors.len();
        let mut b = self.preamble(PREAMBLE);
        put_u32(&mut b, n as u32);
        for p in &self.precursors {
            b.extend(Self::reaction(p, SLOT - 32));
        }
        put_u32(&mut b, 0);
        b.extend(self.window_and_lists());
        let len = PREAMBLE + 96 + SLOT * n;
        assert!(b.len() <= len, "too many coefficients and voltages");
        b.resize(len, 0);
        b
    }

    /// A described version 66 event, as long as what it holds: the counted reactions in 56-byte slots, one window, the calibration, the
    /// voltages, a closing word and the event's `name` (a targeted scan carries its compound's).
    pub fn v66_described(&self, name: &str) -> Vec<u8> {
        let mut b = self.preamble(PREAMBLE);
        put_u32(&mut b, self.precursors.len() as u32);
        for p in &self.precursors {
            b.extend(Self::reaction(p, SLOT - 32));
        }
        put_u32(&mut b, 1);
        b.extend(self.window_and_lists());
        put_u32(&mut b, 0);
        b.extend(crate::bytes::pascal(name));
        b
    }
}
