use super::*;

fn note(key: &str, place: &str) -> Value {
    Value::Obj(vec![("key".into(), s(key)), ("place".into(), s(place))])
}

#[test]
fn a_whole_read_is_complete_and_says_read_everywhere() {
    let r = build(&Losses::complete(40), &[], None);
    assert_eq!(r.get("schema").unwrap().str(), Some("read-report/1"));
    assert_eq!(r.get("read_percent").unwrap().f64(), Some(100.0));
    assert_eq!(r.get("complete").unwrap().bool(), Some(true));
    assert!(r.get("version").unwrap().is_null());
    assert_eq!(r.get("parts").unwrap().arr().len(), 1);
}

#[test]
fn a_lost_scan_and_an_undecoded_part_are_two_parts_and_a_percent() {
    let l = Losses::of(40, 39, "warn.file.truncated");
    let notes = [note("meta.notDecoded", "Scan trailer: records not found")];
    let r = build(&l, &notes, None);
    assert_eq!(r.get("read_percent").unwrap().f64(), Some(97.5));
    assert_eq!(r.get("complete").unwrap().bool(), Some(false));
    let parts = r.get("parts").unwrap().arr();
    let state = |i: usize| parts[i].get("state").unwrap().str().unwrap().to_string();
    assert_eq!(
        (state(0), state(1)),
        (SKIPPED.to_string(), NOT_DECODED.to_string())
    );
    assert_eq!(
        parts[0].get("key").unwrap().str(),
        Some("warn.file.truncated")
    );
    assert_eq!(
        r.get("losses").unwrap().get("read").unwrap().f64(),
        Some(39.0)
    );
}

#[test]
fn a_version_that_was_not_checked_is_an_assumed_part() {
    let v = Version {
        found: "70",
        read_as: "66",
        verified: false,
    };
    let r = build(&Losses::complete(3), &[], Some(v));
    assert_eq!(r.get("complete").unwrap().bool(), Some(false));
    assert_eq!(
        r.get("version").unwrap().get("read_as").unwrap().str(),
        Some("66")
    );
    let last = r.get("parts").unwrap().arr().last().unwrap();
    assert_eq!(last.get("state").unwrap().str(), Some(ASSUMED));
    let checked = Version {
        verified: true,
        ..v
    };
    assert_eq!(
        build(&Losses::complete(3), &[], Some(checked))
            .get("complete")
            .unwrap()
            .bool(),
        Some(true)
    );
}

#[test]
fn damaged_chromatograms_and_an_empty_file_are_counted() {
    let l = Losses::complete(10).with_damaged(0, 2);
    let r = build(&l, &[], None);
    assert!(r
        .get("parts")
        .unwrap()
        .arr()
        .iter()
        .any(|p| p.get("part").unwrap().str() == Some("chromatograms")));
    assert_eq!(read_percent(&Losses::complete(0)), 100.0);
    assert_eq!(
        build(
            &Losses::complete(5),
            &[Value::Null, note("meta.truncated", "cut")],
            None
        )
        .get("parts")
        .unwrap()
        .arr()
        .len(),
        2
    );
}
