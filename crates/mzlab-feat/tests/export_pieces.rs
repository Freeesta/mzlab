//! The table exports in pieces: a table big enough for several pieces gives the same bytes as the whole text, and every piece ends at a line break.
use mzlab_feat::export::{self, Ctx};
use mzlab_feat::export_mztab;
use mzlab_feat::samples::propose;
use mzlab_feat::table::{Aligned, CELL_DETECTED};

fn big() -> Aligned {
    let mut t = Aligned::with_capacity(3, 3000);
    for i in 0..3000 {
        t.mz.push(100.0 + f64::from(i) * 0.37);
        t.rt.push(1.0 + f64::from(i) * 0.002);
        for k in 0..3 {
            t.area.push(1e5 + f64::from(i * 3 + k));
            t.height.push(1e4);
            t.apex_rt.push(1.0);
            t.width.push(0.1);
            t.state.push(CELL_DETECTED);
        }
    }
    t
}

fn pieces(f: impl FnOnce(&mut dyn FnMut(&str))) -> Vec<String> {
    let mut v = Vec::new();
    f(&mut |p| v.push(p.to_string()));
    v
}

#[test]
fn every_text_export_leaves_in_several_pieces_that_join_into_the_whole_text() {
    let t = big();
    let s = propose(&["a.mzML", "b.mzML", "c.mzML"].map(|n| (n.to_string(), "00".repeat(32))));
    let c = Ctx {
        table: &t,
        samples: &s,
        view: None,
        table_sha256: "ab",
        polarity: 1,
    };
    type W<'a> = Box<dyn Fn(&mut dyn FnMut(&str)) + 'a>;
    let cases: Vec<(&str, W, String)> = vec![
        (
            "csv_full",
            Box::new(|e| export::csv_full_to(&c, false, e)),
            export::csv_full(&c, false),
        ),
        (
            "quant",
            Box::new(|e| export::quant_to(&c, e)),
            export::quant(&c),
        ),
        (
            "csv_semicolon",
            Box::new(|e| export::csv_semicolon_to(&c, e)),
            export::csv_semicolon(&c),
        ),
        (
            "xlsx_rows",
            Box::new(|e| export::xlsx_rows_to(&c, e)),
            export::xlsx_rows(&c),
        ),
        (
            "mztab",
            Box::new(|e| export_mztab::mztab_to(&c, true, e)),
            export_mztab::mztab_with(&c, true),
        ),
    ];
    for (name, run, whole) in cases {
        let p = pieces(|e| run(e));
        assert!(p.len() > 2, "{name}: {} pieces", p.len());
        assert_eq!(p.concat(), whole, "{name}");
        if name != "xlsx_rows" {
            assert!(
                p.iter().all(|x| x.ends_with('\n')),
                "{name}: a piece ends inside a line"
            );
        }
        assert!(
            p.iter()
                .all(|x| x.len() < 2 * mzlab_feat::export_write::CHUNK),
            "{name}: a piece is too large"
        );
    }
}
