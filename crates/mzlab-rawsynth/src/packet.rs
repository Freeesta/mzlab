//! A scan packet of an FT analyzer (Orbitrap): a header of 8 words, the scan range, the profile, the centroid list, the resolutions and the noise nodes.
use crate::bytes::{put_f32, put_f64, put_u32};

/// One chunk of profile bins: its first bin, its m/z correction and its values.
#[derive(Clone, Debug)]
pub struct ProfileChunk {
    pub first: u32,
    pub fudge: f32,
    pub values: Vec<f32>,
}

/// A profile on a frequency grid: bin `k` sits at `first + k * step` Hz.
#[derive(Clone, Debug)]
pub struct Profile {
    pub first: f64,
    pub step: f64,
    pub bins: u32,
    /// The layout word (1: one m/z correction per chunk).
    pub layout: u32,
    pub chunks: Vec<ProfileChunk>,
}

/// What a packet holds.
#[derive(Clone, Debug, Default)]
pub struct FtPacket {
    pub low: f32,
    pub high: f32,
    pub profile: Option<Profile>,
    /// (m/z, intensity), narrow (`f32` m/z).
    pub centroids: Vec<(f32, f32)>,
    pub resolutions: Vec<f32>,
    /// (m/z, noise, baseline).
    pub noise: Vec<[f32; 3]>,
}

impl FtPacket {
    /// The packet bytes.
    pub fn bytes(&self) -> Vec<u8> {
        let n = self.centroids.len() as u32;
        let prof_words = self.profile.as_ref().map_or(0, |p| {
            6 + p
                .chunks
                .iter()
                .map(|c| 3 + c.values.len() as u32)
                .sum::<u32>()
        });
        let mut b = Vec::new();
        put_u32(&mut b, 1); // windows
        put_u32(&mut b, prof_words);
        put_u32(&mut b, 1 + 2 * n);
        put_u32(&mut b, self.profile.as_ref().map_or(0, |p| p.layout));
        put_u32(&mut b, 0); // descriptors
        put_u32(&mut b, 1 + self.resolutions.len() as u32);
        put_u32(&mut b, 3 * self.noise.len() as u32);
        put_u32(&mut b, 0);
        put_f32(&mut b, self.low);
        put_f32(&mut b, self.high);
        if let Some(p) = &self.profile {
            put_f64(&mut b, p.first);
            put_f64(&mut b, p.step);
            put_u32(&mut b, p.chunks.len() as u32);
            put_u32(&mut b, p.bins);
            for c in &p.chunks {
                put_u32(&mut b, c.first);
                put_u32(&mut b, c.values.len() as u32);
                put_f32(&mut b, c.fudge);
                for &v in &c.values {
                    put_f32(&mut b, v);
                }
            }
        }
        put_u32(&mut b, n);
        for &(m, i) in &self.centroids {
            put_f32(&mut b, m);
            put_f32(&mut b, i);
        }
        put_u32(&mut b, self.resolutions.len() as u32);
        for &r in &self.resolutions {
            put_f32(&mut b, r);
        }
        for node in &self.noise {
            for &x in node {
                put_f32(&mut b, x);
            }
        }
        b
    }

    /// The TIC, the base peak intensity and its m/z, from the centroids (the first of equal peaks).
    pub fn stats(&self) -> (f64, f64, f64) {
        let (mut tic, mut bi, mut bm) = (0f64, 0f64, 0f64);
        for &(m, i) in &self.centroids {
            tic += f64::from(i);
            if f64::from(i) > bi {
                bi = f64::from(i);
                bm = f64::from(m);
            }
        }
        (tic, bi, bm)
    }
}
