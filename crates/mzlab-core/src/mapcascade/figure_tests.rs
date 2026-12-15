use super::*;

fn demo(trace: &[f32]) -> String {
    let r = [
        Ridge {
            mz: 150.0,
            height: 9.0,
            trace,
        },
        Ridge {
            mz: 200.5,
            height: 4.0,
            trace,
        },
    ];
    svg(&Cascade {
        rt0: 0.0,
        rt1: 12.0,
        hr: false,
        sampled: None,
        ridges: &r,
    })
    .unwrap()
}

#[test]
fn the_figure_is_deterministic_and_names_every_channel() {
    let t = [0.0, 1.0, 9.0, 3.0, 0.0];
    let a = demo(&t);
    assert_eq!(a, demo(&t));
    assert!(a.starts_with("<svg") || a.starts_with("<?xml"));
    for needle in [
        "150.0",
        "200.5",
        "9.00e+0",
        "4.00e+0",
        "Retention time (min)",
    ] {
        assert!(a.contains(needle), "{needle}");
    }
}

#[test]
fn a_gap_in_the_scans_and_a_lone_scan_are_drawn_without_inventing_points() {
    let t = [1.0f32; 6];
    let r = [Ridge {
        mz: 100.0,
        height: 1.0,
        trace: &t,
    }];
    let some = svg(&Cascade {
        rt0: 0.0,
        rt1: 1.0,
        hr: true,
        sampled: Some(&[1, 0, 1, 1, 0, 0]),
        ridges: &r,
    })
    .unwrap();
    let one = svg(&Cascade {
        rt0: 0.0,
        rt1: 1.0,
        hr: true,
        sampled: Some(&[0, 0, 1, 0, 0, 0]),
        ridges: &r,
    })
    .unwrap();
    assert!(some.contains("100.0000") && one.contains("100.0000"));
    assert_ne!(some, one);
    assert!(svg(&Cascade {
        rt0: 0.0,
        rt1: 1.0,
        hr: false,
        sampled: None,
        ridges: &[]
    })
    .is_err());
}

#[test]
fn the_exponent_text_matches_the_page() {
    assert_eq!(exp2(12345.0), "1.23e+4");
    assert_eq!(exp2(0.05), "5.00e-2");
}
