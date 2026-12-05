use super::run;
use mzlab_core::area_unit::{lr_auto_json_in, AreaUnit};
use mzlab_core::peakq_lrauto::{lr_auto_integrate, lr_auto_json, LrAutoParams, Split};

fn args(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

// two touching jagged peaks and one alone, 1.5 s cycle (the low-resolution test traces of mzlab-core)
fn trace() -> (Vec<f64>, Vec<f64>) {
    let rt: Vec<f64> = (0..280).map(|i| f64::from(i) * 0.025).collect();
    let g = |t: f64, c: f64, h: f64| h * (-((t - c) / 0.06).powi(2) / 2.0).exp();
    let y = rt
        .iter()
        .enumerate()
        .map(|(i, &t)| {
            g(t, 2.0, 2.0e4)
                + g(t, 2.24, 1.2e4)
                + g(t, 5.0, 8.0e3)
                + 200.0
                + f64::from(i as u32 % 5) * 30.0
        })
        .collect();
    (rt, y)
}

fn write(rt: &[f64], y: &[f64], tag: &str) -> std::path::PathBuf {
    let f = std::env::temp_dir().join(format!(
        "mzlab_peak_auto_lr_{tag}_{}.csv",
        std::process::id()
    ));
    let body: Vec<String> = rt.iter().zip(y).map(|(a, b)| format!("{a},{b}")).collect();
    std::fs::write(&f, format!("rt,y\n{}", body.join("\n"))).unwrap();
    f
}

#[test]
fn the_output_is_the_core_json_byte_for_byte() {
    let (rt, y) = trace();
    let f = write(&rt, &y, "core");
    let p = f.to_str().unwrap();
    let o = run(args(&[p]));
    assert_eq!(o.code, 0);
    let core = lr_auto_integrate(&rt, &y, rt[0], rt[rt.len() - 1], LrAutoParams::default());
    assert_eq!(core.peaks.len(), 3);
    let out = String::from_utf8(o.stdout).unwrap();
    assert_eq!(
        out,
        format!("{}\n", lr_auto_json_in(&rt, &core, AreaUnit::Seconds))
    );
    // the value-state word of the trace and of each of its 3 peaks, beside their S/N
    assert_eq!(out.matches("\"state\":\"detected\"").count(), 4, "{out}");
    // the dialog names, in the units of the page (valley in %)
    let o = run(args(&[
        p,
        "--set",
        "half=3",
        "--set",
        "valley=0.3",
        "--set",
        "sn=4",
        "--set",
        "min_pts=6",
        "--set",
        "despike=0",
        "--split",
        "valley",
        "--from",
        "4",
        "--to",
        "6",
    ]));
    let want = LrAutoParams {
        half: 3,
        valley: 0.3,
        snr: 4.0,
        min_pts: 6,
        despike: false,
        split: Split::Valley,
    };
    assert_eq!(
        String::from_utf8(o.stdout).unwrap(),
        format!(
            "{}\n",
            lr_auto_json_in(
                &rt,
                &lr_auto_integrate(&rt, &y, 4.0, 6.0, want),
                AreaUnit::Seconds
            )
        )
    );
    // the old unit stays selectable and is the old bytes
    let o = run(args(&[p, "--area-unit", "min"]));
    let core = lr_auto_integrate(&rt, &y, rt[0], rt[rt.len() - 1], LrAutoParams::default());
    assert_eq!(
        String::from_utf8(o.stdout).unwrap(),
        format!("{}\n", lr_auto_json(&rt, &core))
    );
    assert_eq!(run(args(&[p, "--area-unit", "h"])).code, 2);
    let _ = std::fs::remove_file(&f);
}

#[test]
fn bad_arguments_are_refused() {
    assert_ne!(run(args(&[])).code, 0);
    assert_eq!(run(args(&["x.csv", "--split", "tangent"])).code, 2);
    assert_ne!(run(args(&["x.csv", "--set", "half=-1"])).code, 0);
    assert_ne!(run(args(&["x.csv", "--set", "valley=30"])).code, 0);
    assert_ne!(run(args(&["x.csv", "--set", "hr_sn=3"])).code, 0);
    assert_eq!(run(args(&["--help"])).code, 0);
}

// the names of the output's "params" are the --set names; the old dialog names still work, log a note and keep their units (valley in %)
#[test]
fn old_set_names_are_aliases_with_a_note() {
    let (rt, y) = trace();
    let f = write(&rt, &y, "alias");
    let p = f.to_str().unwrap();
    let new = run(args(&[p, "--set", "sn=4", "--set", "valley=0.3"]));
    let old = run(args(&[p, "--set", "lr_sn=4", "--set", "lr_valley=30"]));
    assert_eq!(new.stdout, old.stdout);
    assert!(new.stderr.is_empty());
    assert!(
        old.stderr.contains("lr_sn is the old name of sn"),
        "{}",
        old.stderr
    );
    assert!(
        old.stderr.contains("lr_valley is the old name of valley"),
        "{}",
        old.stderr
    );
    let out = String::from_utf8(new.stdout).unwrap();
    assert!(
        out.contains("\"sn\":4,") && out.contains("\"valley\":0.3,"),
        "{out}"
    );
    let _ = std::fs::remove_file(&f);
}

// the shape gates (`shape_gates`): --set min_half/max_fwhm/max_asym are the core's gated bytes (those of the page's lr_auto_integrate, slots 7-9);
// off = the old bytes; a value out of range is err.peak.shapeGate, exit 2
#[test]
fn shape_gates_are_the_core_gated_bytes_and_a_bad_value_exits_2() {
    use mzlab_core::area_unit::lr_auto_json_gated_in;
    use mzlab_core::shape_gates::ShapeGates;
    let (rt, y) = trace();
    let f = write(&rt, &y, "gates");
    let p = f.to_str().unwrap();
    let core = lr_auto_integrate(&rt, &y, rt[0], rt[rt.len() - 1], LrAutoParams::default());
    let plain = run(args(&[p]));
    assert_eq!(run(args(&[p, "--set", "min_half=0"])).stdout, plain.stdout);
    let o = run(args(&[p, "--set", "min_half=500", "--set", "max_asym=1.5"]));
    assert_eq!(o.code, 0, "{}", o.stderr);
    let g = ShapeGates {
        min_half: 500,
        max_fwhm: 0.0,
        max_asym: 1.5,
    };
    let cs = g.lr_checks(&rt, &y, &core);
    let want = lr_auto_json_gated_in(&rt, &core, AreaUnit::Seconds, Some((&g, &cs)));
    let out = String::from_utf8(o.stdout).unwrap();
    assert_eq!(out, format!("{want}\n"));
    assert_eq!(out.matches("\"state\":\"forced\"").count(), 4, "{out}");
    assert_eq!(out.matches("\"shape_checks\":[").count(), 3, "{out}");
    for (kv, v) in [
        ("min_half=1.5", "1.5"),
        ("max_asym=0.5", "0.5"),
        ("max_fwhm=x", "x"),
    ] {
        let o = run(args(&[p, "--set", kv]));
        assert_eq!(o.code, 2, "{kv}");
        let e = o.error.expect("error/1");
        assert_eq!(e.key, "err.peak.shapeGate", "{kv}");
        assert!(
            e.params.iter().any(|(k, x)| k == "value" && x == v),
            "{kv}: {:?}",
            e.params
        );
    }
    let _ = std::fs::remove_file(&f);
}
