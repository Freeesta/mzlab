// The lead of the first hit: the competitor search starts after the winner, so a lone anonymous hit has an infinite lead.
use super::*;

fn hit(name: &str, ik: &str, ent: f64) -> Cand {
    Cand {
        name: name.into(),
        ik: ik.into(),
        ent: Some(ent),
        ..Cand::default()
    }
}

#[test]
fn a_lone_anonymous_hit_has_an_infinite_lead() {
    assert_eq!(margin(&[hit("NA", "", 0.9)], "ent"), Some(f64::INFINITY));
}

#[test]
fn two_distinct_anonymous_hits_stay_competitors() {
    let m = margin(&[hit("NA", "", 0.9), hit("null", "", 0.6)], "ent").unwrap();
    assert!((m - 0.3).abs() < 1e-12);
}

#[test]
fn the_same_compound_is_skipped_and_the_next_one_counts() {
    let l = [
        hit("A", "AAAAAAAAAAAAAA-X", 0.9),
        hit("a [M+H]+", "", 0.8),
        hit("B", "BBBBBBBBBBBBBB-X", 0.5),
    ];
    let m = margin(&l, "ent").unwrap();
    assert!((m - 0.4).abs() < 1e-12);
}
