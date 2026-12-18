//! A scan event: in version 66 a preamble of 136 bytes and a body of 152, 288 bytes in all; in version 64 a preamble of 128 bytes and a body as long as
//! what it holds.
use crate::bytes::put_u32;

const PREAMBLE: usize = 136;
/// Bytes of the preamble of a version 64 scan event.
pub const PREAMBLE_V64: usize = 128;
/// Bytes of a version 66 scan event.
pub const EVENT_LEN: usize = 288;

/// The precursor of a dependent scan.
#[derive(Clone, Copy, Debug)]
pub struct Precursor {
    pub mz: f64,
    pub width: f64,
    pub energy: f64,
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
    /// Byte 24 (4 = HCD).
    pub activation: u8,
    /// Byte 40 (4 = FTMS, 7 = ASTMS).
    pub analyzer: u8,
    pub precursor: Option<Precursor>,
    pub low: f64,
    pub high: f64,
    /// The mass calibration (Orbitrap: 5 coefficients, m/z = B / f² with B the fourth).
    pub coefficients: Vec<f64>,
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
            precursor: None,
            low,
            high,
            coefficients: vec![0.0, 0.0, 0.0, b, 0.0],
        }
    }

    /// An Orbitrap HCD MS2 of `mz` (width 1, energy 30), centroided.
    pub fn ftms_ms2(mz: f64, low: f64, high: f64, b: f64) -> Self {
        Self {
            level: 2,
            dependent: true,
            activation: 4,
            precursor: Some(Precursor {
                mz,
                width: 1.0,
                energy: 30.0,
            }),
            ..Self::ftms_full(false, low, high, b)
        }
    }

    /// The preamble bytes the reader reads, in a preamble of `len` bytes.
    fn preamble(&self, len: usize) -> Vec<u8> {
        let mut p = vec![0u8; len];
        p[4] = u8::from(self.positive);
        p[5] = u8::from(self.profile);
        p[6] = self.level;
        p[10] = u8::from(self.dependent);
        p[11] = self.ionization;
        p[24] = self.activation;
        p[40] = self.analyzer;
        p
    }

    /// The version 64 bytes: preamble, precursors, one mass range, the calibration, two empty lists.
    pub fn v64(&self) -> Vec<u8> {
        let mut b = self.preamble(PREAMBLE_V64);
        put_u32(&mut b, u32::from(self.precursor.is_some()));
        if let Some(p) = self.precursor {
            for x in [p.mz, p.width, p.energy] {
                b.extend(x.to_le_bytes());
            }
            b.extend([0u8; 8]);
        }
        put_u32(&mut b, 1);
        b.extend(self.low.to_le_bytes());
        b.extend(self.high.to_le_bytes());
        put_u32(&mut b, self.coefficients.len() as u32);
        for x in &self.coefficients {
            b.extend(x.to_le_bytes());
        }
        put_u32(&mut b, 0); // voltages
        put_u32(&mut b, 0);
        b
    }

    /// The 288 bytes of version 66.
    pub fn v66(&self) -> Vec<u8> {
        let mut p = self.preamble(EVENT_LEN);
        let body = &mut p[PREAMBLE..];
        if let Some(pr) = self.precursor {
            body[4..8].copy_from_slice(&1u32.to_le_bytes());
            body[8..16].copy_from_slice(&pr.mz.to_le_bytes());
            body[16..24].copy_from_slice(&pr.width.to_le_bytes());
            body[24..32].copy_from_slice(&pr.energy.to_le_bytes());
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
}
