//! `shape` of a followed window (synthetic traces): the same peak later scores near 1, a peak with a shoulder clearly less, a window too narrow
//! for `SHAPE_MIN` points leaves the cell empty and says how many it had; the source row has no shape.

use super::super::tests::trace;
use super::super::*;
use super::SHAPE_MIN;

/// The `shape` and `shape_points` cells of each sample's row, by sample name.
fn shapes(files: &str, a: f64, b: f64) -> Vec<(String, String, String)> {
    let w = format!(r#"[{{"file":0,"tr":0,"a":{a},"b":{b},"follow":true}}]"#);
    let t = table_text(files, &w, false).unwrap();
    let head: Vec<&str> = t.lines().next().unwrap().split(',').collect();
    assert_eq!(&head[head.len() - 2..], ["shape", "shape_points"], "{t}");
    t.lines()
        .skip(1)
        .map(|l| {
            let c: Vec<&str> = l.split(',').collect();
            (
                c[1].to_string(),
                c[c.len() - 2].to_string(),
                c[c.len() - 1].to_string(),
            )
        })
        .collect()
}

fn files() -> String {
    let f = |name: &str, peaks: &[(f64, f64)]| {
        format!(
            "{{\"name\":\"{name}\",\"transitions\":[{}]}}",
            trace(Some(310.2), Some(150.1), "", peaks)
        )
    };
    format!(
        "[{},{},{}]",
        f("src.mzML", &[(3.0, 9e4)]),
        f("later.mzML", &[(3.04, 4e4)]),
        f("shoulder.mzML", &[(3.0, 9e4), (3.1, 7e4)])
    )
}

#[test]
fn the_same_peak_later_matches_and_a_shoulder_does_not() {
    let r = shapes(&files(), 2.85, 3.15);
    let of = |n: &str| r.iter().find(|x| x.0 == n).unwrap().clone();
    assert_eq!(
        (of("src").1, of("src").2),
        (String::new(), String::new()),
        "the source row has no shape: {r:?}"
    );
    let later: f64 = of("later").1.parse().unwrap();
    let shoulder: f64 = of("shoulder").1.parse().unwrap();
    assert!(later > 0.99, "{r:?}");
    assert!(shoulder < 0.95 && later - shoulder > 0.05, "{r:?}");
    assert!(
        of("later").2.parse::<usize>().unwrap() >= SHAPE_MIN,
        "{r:?}"
    );
}

#[test]
fn too_few_points_leave_the_shape_empty_with_the_count() {
    let r = shapes(&files(), 2.99, 3.03);
    let later = r.iter().find(|x| x.0 == "later").unwrap();
    assert_eq!(later.1, "", "{r:?}");
    let n: usize = later.2.parse().unwrap();
    assert!(n > 0 && n < SHAPE_MIN, "{r:?}");
}

#[test]
fn the_shifts_document_carries_the_shape() {
    let s = follow_text(&files(), r#"{"file":0,"tr":0,"a":2.85,"b":3.15}"#).unwrap();
    assert!(
        s.contains("\"shape\":0.9") || s.contains("\"shape\":1,"),
        "{s}"
    );
    assert!(s.contains("\"shape_points\":"), "{s}");
}
