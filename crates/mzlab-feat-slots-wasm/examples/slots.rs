//! Native reference of the bridge: prints the `feature-slots/1` of one row of a table, the same bytes the `.wasm` gives (`tests/test_feat_slots_wasm.py`).
//! usage: slots <table.mzfeat> <samples.json> <id> <output name> [uv_query | links LINKS.json | row LINKS.json | pillars PILLARS.json]
//! (`uv_query`: the table's side of the UV-Vis slot, `table_uv_query`; `links`: the slots with an `ms2links/1`; `row`: the `row/2` with it, `table_row`;
//! `pillars`: the slots with a `pillars/1` of `tp.pillars`)
use mzlab_feat::store::Slice;
use mzlab_ops::run::table::core;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let table = std::fs::read(&a[0]).expect("table");
    let samples = std::fs::read_to_string(&a[1]).expect("samples");
    let id: u32 = a[2].parse().expect("id");
    if a.get(4).is_some_and(|k| k == "uv_query") {
        print!(
            "{}",
            mzlab_ops::run::table::uv::uv_query_json(
                &mut Slice(&table),
                table.len() as u64,
                &samples,
                id
            )
            .expect("uv query")
        );
        return;
    }
    let file = a
        .get(5)
        .map(|p| std::fs::read_to_string(p).expect("links or pillars"))
        .unwrap_or_default();
    let by_pillars = a.get(4).is_some_and(|k| k == "pillars");
    let (links, pillars) = if by_pillars {
        (String::new(), file)
    } else {
        (file, String::new())
    };
    if a.get(4).is_some_and(|k| k == "row") {
        let out = core::row_json(&mut Slice(&table), table.len() as u64, &samples, id, &links);
        print!("{}", out.expect("row"));
        return;
    }
    let out = core::slots_json(
        &mut Slice(&table),
        table.len() as u64,
        &samples,
        id,
        &a[3],
        &links,
        &pillars,
    )
    .expect("slots");
    print!("{out}");
}
