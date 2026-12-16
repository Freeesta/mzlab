//! The properties the background correction promises (moved from tests/fondo_node.js with the arithmetic): linearity of the stretch levels, nothing clipped,
//! a centred automatic baseline, a peak keeping its area, the initial zone and the detection of the solvent front. Seeded synthetic traces.
use mzlab_core::trace_fondo::{apply, auto, front, zone_end, Fondo, Stat};

struct Rng(u64);
impl Rng {
    fn uni(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 11) as f64 + 0.5) / (1u64 << 53) as f64
    }
    fn gauss(&mut self) -> f64 {
        (-2.0 * self.uni().ln()).sqrt() * (2.0 * std::f64::consts::PI * self.uni()).cos()
    }
}

const N: usize = 3000;
const SD: f64 = 1000.0;

fn axis() -> Vec<f64> {
    (0..N).map(|i| i as f64 * 0.01).collect()
}

fn noise(r: &mut Rng) -> Vec<f64> {
    (0..N).map(|_| 5000.0 + SD * r.gauss()).collect()
}

fn peak(x: &[f64], h: f64, c: f64, fwhm: f64) -> Vec<f64> {
    x.iter()
        .map(|t| h * (-4.0 * 2f64.ln() * ((t - c) / fwhm).powi(2)).exp())
        .collect()
}

fn tract(stat: Stat, a: (f64, f64), b: Option<(f64, f64)>) -> Fondo {
    Fondo::Tract { stat, a, b }
}

#[test]
fn stretch_backgrounds_are_linear() {
    let (x, mut r) = (axis(), Rng(12345));
    let y: Vec<f64> = noise(&mut r)
        .iter()
        .zip(&x)
        .map(|(v, t)| v + 20.0 * t * 100.0)
        .collect();
    let b = noise(&mut r);
    let f = 0.7;
    let d: Vec<f64> = y.iter().zip(&b).map(|(v, w)| v - f * w).collect();
    for fo in [
        tract(Stat::Mean, (0.2, 2.0), None),
        tract(Stat::Line, (0.2, 2.0), Some((25.0, 28.0))),
    ] {
        let (l, ry, rb) = (
            apply(&x, &d, &fo).unwrap().y,
            apply(&x, &y, &fo).unwrap().y,
            apply(&x, &b, &fo).unwrap().y,
        );
        assert!(l
            .iter()
            .enumerate()
            .all(|(i, v)| (v - (ry[i] - f * rb[i])).abs() < 1e-6));
    }
}

#[test]
fn nothing_is_clipped_and_the_automatic_baseline_is_centred() {
    let (x, mut r) = (axis(), Rng(7));
    let t = apply(&x, &noise(&mut r), &tract(Stat::Mean, (0.2, 2.0), None)).unwrap();
    assert!(
        t.y.iter().cloned().fold(f64::INFINITY, f64::min) < -2.0 * SD,
        "negatives kept"
    );
    let a = apply(&x, &noise(&mut r), &Fondo::Auto { w: 1.0, zd: None }).unwrap();
    let mean = a.y.iter().sum::<f64>() / N as f64;
    assert!(mean.abs() < 0.2 * SD, "centred mean {mean}");
    assert!(a.baseline.unwrap().1 > 0.0 && a.zone_end == Some(zone_end(&x, None)));
}

#[test]
fn a_narrow_peak_keeps_its_area() {
    let x = axis();
    let p = peak(&x, 40000.0, 15.0, 0.3);
    let y: Vec<f64> = p.iter().map(|v| v + 5000.0).collect();
    let c = apply(&x, &y, &Fondo::Auto { w: 1.0, zd: None }).unwrap();
    let a: f64 = p.iter().sum();
    let b: f64 =
        c.y.iter()
            .zip(&x)
            .filter(|(_, t)| **t > 13.0 && **t < 17.0)
            .map(|(v, _)| v)
            .sum();
    assert!(b / a > 0.95 && b / a < 1.05, "area {}", b / a);
}

#[test]
fn the_front_is_found_and_does_not_lift_the_baseline() {
    let (x, mut r) = (axis(), Rng(99));
    let fr = peak(&x, 80000.0, 0.8, 0.25);
    let y: Vec<f64> = noise(&mut r).iter().zip(&fr).map(|(v, f)| v + f).collect();
    let e = front(&x, &y);
    assert!(e.is_some_and(|e| e > 0.8 && e < 1.6), "front end {e:?}");
    assert_eq!(front(&x, &noise(&mut r)), None);
    let bl = auto(&x, &y, 1.0, e).unwrap();
    assert!(
        (bl[0] - 5000.0).abs() < SD && (bl[100] - 5000.0).abs() < SD,
        "baseline in the zone {}",
        bl[0]
    );
    assert_eq!(zone_end(&x, None), 0.5);
    assert_eq!(zone_end(&x, Some(1.2)), 1.2);
    assert!(
        auto(&x[..40], &y[..40], 1.0, None).is_none(),
        "too short: no baseline"
    );
}

/// Valve to waste: exact zeros for the first minute and the last 40 s, a floor of ~25 000 with noise, a slow drift down and a peak.
fn divert_trace() -> (Vec<f64>, Vec<f64>) {
    let n = 1100;
    let x: Vec<f64> = (0..n).map(|i| i as f64 * 0.05).collect();
    let noise = |i: usize| ((i as f64 * 12.9898).sin() * 43758.5453).fract();
    let y = (0..n)
        .map(|i| {
            if !(20..n - 12).contains(&i) {
                return 0.0;
            }
            let peak = 4.0e5 * (-(((i as f64) - 400.0) / 6.0).powi(2) / 2.0).exp();
            25_000.0 + 2_000.0 * noise(i) - i as f64 * 8.0 + peak
        })
        .collect();
    (x, y)
}

#[test]
fn auto_background_leaves_the_divert_zeros_out() {
    let (x, y) = divert_trace();
    let c = apply(&x, &y, &Fondo::Auto { w: 1.0, zd: None }).unwrap();
    assert!(c.zone_end.unwrap() >= 1.0, "zone ends at {:?}", c.zone_end);
    let (lo, hi) = c.baseline.unwrap();
    assert!(lo > 10_000.0 && hi < 60_000.0, "baseline {lo}..{hi}");
    // Away from the peak the corrected trace sits around 0, not at the floor.
    let mid: f64 = c.y[600..900].iter().sum::<f64>() / 300.0;
    assert!(mid.abs() < 5_000.0, "mean {mid}");
    assert_eq!(c.y.len(), y.len());
}
