//! The opt-in `blank_fold` column of the CSV full: off, the bytes are the ones without the parameter; on, one column at the end holds the fold of the first
//! blank rule of the view (sample level over blank level), empty where no blank level above 0 exists or the view has no blank rule.

use mzlab_feat::export::{csv_full, csv_full_fold_to, Ctx};
use mzlab_feat::filters::Rule;
use mzlab_feat::norm::Method;
use mzlab_feat::samples::{propose, Sample};
use mzlab_feat::table::{Aligned, CELL_ABSENT, CELL_DETECTED};
use mzlab_feat::view;

fn table() -> Aligned {
    let rows: [(f64, f64, [f64; 3]); 3] = [
        (200.0, 5.0, [1e5, 1e6, 2e6]),
        (250.0, 6.0, [1e6, 5e5, 4e5]),
        (300.0, 7.0, [0.0, 9e5, 8e5]),
    ];
    let mut t = Aligned::with_capacity(3, rows.len());
    for (mz, rt, areas) in rows {
        t.mz.push(mz);
        t.rt.push(rt);
        for a in areas {
            t.area.push(a);
            t.height.push((a / 10.0) as f32);
            t.apex_rt.push(rt as f32);
            t.width.push(0.1);
            t.state
                .push(if a > 0.0 { CELL_DETECTED } else { CELL_ABSENT });
        }
    }
    t
}

fn samples() -> Vec<Sample> {
    let f: Vec<(String, String)> = ["blank.mzML", "s1.mzML", "s2.mzML"]
        .iter()
        .map(|n| (n.to_string(), "00".repeat(32)))
        .collect();
    propose(&f)
}

fn fold_csv(c: &Ctx) -> String {
    let mut out = String::new();
    csv_full_fold_to(c, false, false, &mut |p| out.push_str(p));
    out
}

#[test]
fn blank_fold_is_the_last_column_and_off_keeps_the_bytes() {
    let (t, s) = (table(), samples());
    let v = view::build(&t, &s, &Method::None, &[Rule::Blank(0.1)]).unwrap();
    let c = Ctx {
        table: &t,
        samples: &s,
        view: Some(&v),
        table_sha256: "ab",
        polarity: 1,
    };
    let (off, on) = (csv_full(&c, false), fold_csv(&c));
    let (off, on): (Vec<&str>, Vec<&str>) = (off.lines().collect(), on.lines().collect());
    assert_eq!(off.len(), on.len());
    assert!(on[0].ends_with(",blank_fold") && !off[0].contains("blank_fold"));
    for (a, b) in off.iter().zip(&on).skip(1) {
        assert!(b.starts_with(&format!("{a},")), "{b}");
    }
    assert!(on[1].ends_with(",20"), "{}", on[1]);
    assert!(on[2].ends_with(",0.5"), "{}", on[2]);
    assert!(
        on[3].ends_with(','),
        "no blank level above 0: the cell is empty: {}",
        on[3]
    );
}

#[test]
fn blank_fold_is_empty_without_a_blank_rule_or_a_view() {
    let (t, s) = (table(), samples());
    let v = view::build(&t, &s, &Method::None, &[Rule::MinArea(1.0)]).unwrap();
    for view in [Some(&v), None] {
        let c = Ctx {
            table: &t,
            samples: &s,
            view,
            table_sha256: "ab",
            polarity: 1,
        };
        let on = fold_csv(&c);
        assert!(on.lines().skip(1).all(|l| l.ends_with(',')), "{on}");
    }
}
