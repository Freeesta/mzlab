//! Matched injections and manual traces keep their identity throughout carry-over.
use mzlab_core::samples::{carryover::carryover, Sample};

#[test]
fn plain_container_requires_one_injection_even_after_explicit_matches() {
    let mut a = Sample::new("run.wiff", "", 1);
    a.sub = "first".into();
    let mut b = Sample::new("blank.wiff", "", 2);
    b.sub = "wash".into();
    b.kind = "blank".into();
    let mut samples = [a, b];
    let plain = "file,id,area\nrun.wiff,x,100\nblank.wiff,x,5\n";
    let report = carryover(&samples, plain, None).unwrap();
    assert_eq!(report.rows[0].percent, Some(5.0));
    let both = format!("{plain}run@first,x,50\n");
    let report = carryover(&samples, &both, None).unwrap();
    assert_eq!(report.rows[0].percent, Some(10.0));
    samples[1].file = "run.wiff".into();
    assert!(carryover(&samples, &both, None).is_err());
}

fn sequence() -> [Sample; 2] {
    let mut blank = Sample::new("B1.mzML", "", 2);
    blank.kind = "blank".into();
    [Sample::new("S1.mzML", "", 1), blank]
}

#[test]
fn literal_separators_and_missing_components_do_not_merge_manual_traces() {
    for csv in [
        "file,channel,label,area\nS1,X / Y,Z,100\nB1,X,Y / Z,5\n",
        "file,panel,channel,label,area\nS1,X,,Y,100\nB1,,X,Y,5\n",
    ] {
        let r = carryover(&sequence(), csv, None).unwrap();
        assert_eq!(r.ids.len(), 2);
        assert_ne!(r.ids[0], r.ids[1]);
        assert!(r.rows.iter().all(|row| row.reason == "not_in_table"));
    }
}

#[test]
fn unmatched_windows_do_not_split_peaks_with_retention_time_drift() {
    let csv = "file,channel,area,start_min,end_min\nS1,A,100,1,2\nB1,A,5,1.1,2.1\nother,A,10,1,2\nother,A,12,3,4\n";
    let r = carryover(&sequence(), csv, None).unwrap();
    assert_eq!(r.ids, ["A"]);
    assert_eq!(r.unmatched, ["other"]);
    assert_eq!(r.rows[0].percent, Some(5.0));
}

#[test]
fn keyed_cells_keep_the_first_area_and_escape_both_states() {
    let csv =
        "file,id,area,state\nS1,X,100,\"detected,reviewed\"\nS1,X,1,wrong\nB1,X,5,\"a\"\"b\"\n";
    let r = carryover(&sequence(), csv, None).unwrap();
    assert_eq!(r.duplicates, 1);
    assert_eq!(r.rows[0].percent, Some(5.0));
    assert!(r
        .csv()
        .contains(r#",100,"detected,reviewed",5,"a""b",5,measured,"#));
}

#[test]
fn malformed_nonempty_areas_are_not_missing_peaks() {
    for value in ["oops", "NaN", "inf", "-inf"] {
        let csv = format!("file,id,area,state\nS1,x,100,\nB1,x,{value},");
        assert!(carryover(&sequence(), &csv, None).is_err());
        assert!(carryover(&sequence(), &format!("{csv}absent"), None).is_ok());
    }
    assert!(carryover(&sequence(), "file,id,area\nS1,x,100\nB1,x,\n", None).is_ok());
}

#[test]
fn invalid_areas_only_matter_for_matched_files() {
    let csv = "file,id,area\nS1,x,100\nB1,x,5\nother,x,oops\n";
    let report = carryover(&sequence(), csv, None).unwrap();
    assert_eq!(report.unmatched, ["other"]);
    assert_eq!(report.rows[0].percent, Some(5.0));
    assert!(carryover(&sequence(), &csv.replace("other", "B1"), None).is_err());
}
