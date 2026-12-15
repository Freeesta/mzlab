// The command prints the core JSON byte for byte; invented trace.

use super::run;
use mzlab_core::peakq::candidates::{candidates, CandParams};

fn args(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

// 300 points every 0.01 min: a flat background with a ripple, a spike at 0.8 min and a peak at 2.0 min
fn trace() -> (Vec<f64>, Vec<f64>) {
    let rt: Vec<f64> = (0..300).map(|i| f64::from(i) * 0.01).collect();
    let y: Vec<f64> = rt
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let ripple = [3.0, -2.0, 5.0, -4.0, 1.0, -1.0, 4.0][i % 7];
            let spike = if i == 80 { 3000.0 } else { 0.0 };
            200.0 + ripple + spike + 1500.0 * (-(t - 2.0).powi(2) / 0.0032).exp()
        })
        .collect();
    (rt, y)
}

fn write(tag: &str, rt: &[f64], y: &[f64]) -> std::path::PathBuf {
    let f = std::env::temp_dir().join(format!("mzlab_peak_cand_{tag}_{}.csv", std::process::id()));
    let body: Vec<String> = rt.iter().zip(y).map(|(a, b)| format!("{a},{b}")).collect();
    std::fs::write(&f, format!("rt,y\n{}", body.join("\n"))).unwrap();
    f
}

#[test]
fn the_output_is_the_core_json_and_the_spike_is_refused() {
    let (rt, y) = trace();
    let f = write("json", &rt, &y);
    let o = run(args(&[f.to_str().unwrap()]));
    std::fs::remove_file(&f).ok();
    assert_eq!(o.code, 0, "{}", o.stderr);
    let core = candidates(&rt, &y, CandParams::default()).to_json(&rt);
    let text = String::from_utf8(o.stdout).unwrap();
    assert_eq!(text, format!("{core}\n"));
    assert!(text.contains("\"reason\":\"spike\""), "{text}");
    assert_eq!(text.matches("\"scans\"").count(), 1, "{text}");
    assert!(o.stderr.starts_with("note: 1 candidate(s)"));
}

#[test]
fn set_values_reach_the_engine_and_bad_ones_are_usage_errors() {
    let (rt, y) = trace();
    let f = write("set", &rt, &y);
    let p = f.to_str().unwrap();
    let o = run(args(&[p, "--set", "min_points=400"]));
    assert_eq!(o.code, 0);
    assert!(String::from_utf8(o.stdout)
        .unwrap()
        .contains("\"candidates\":[]"));
    for bad in ["min_sn=x", "max_gap=1", "min_points=0", "noise=2"] {
        assert_eq!(run(args(&[p, "--set", bad])).code, 2, "{bad}");
    }
    std::fs::remove_file(&f).ok();
}
