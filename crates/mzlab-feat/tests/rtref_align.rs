//! `rt_ref` of `features.align` (`rtref_align`): the step value reaches the recipe and comes back in the same text, `off` and a bad value, and the
//! text of the table (the key of every cache) changes only when the reference is set.

use mzlab_core::json::Value;
use mzlab_feat::recipe::Recipe;
use mzlab_feat::steps::recipe_map;

fn set(r: &mut Recipe, v: &str) -> mzlab_core::error::Result<()> {
    recipe_map::apply(
        r,
        "features.align",
        &[("rt_ref".to_string(), Value::Str(v.into()))],
    )
}

fn value(r: &Recipe) -> Value {
    recipe_map::values(r, "features.align")
        .into_iter()
        .find(|(k, _)| k == "rt_ref")
        .map(|(_, v)| v)
        .unwrap()
}

#[test]
fn the_reference_reaches_the_recipe_and_its_value() {
    let mut r = Recipe::default();
    assert_eq!(value(&r), Value::Str("off".into()));
    let plain = r.table_text();
    set(&mut r, "400.2@3.1").unwrap();
    let s = r.screen.rt_ref.unwrap();
    assert_eq!((s.mz, s.rt, s.span), (400.2, 3.1, 0.6));
    assert_eq!(value(&r), Value::Str("400.2@3.1:0.6".into()));
    assert!(r.table_text().ends_with("\nrt_ref=400.2@3.1:0.6"));
    // the value the step gives back is read again as the same reference
    set(&mut r, "400.2@3.1:0.6").unwrap();
    assert_eq!(r.screen.rt_ref, Some(s));
    set(&mut r, "off").unwrap();
    assert!(r.screen.rt_ref.is_none());
    assert_eq!(r.table_text(), plain);
}

#[test]
fn a_bad_reference_is_refused() {
    let mut r = Recipe::default();
    for bad in ["", "400", "400@", "a@2", "400@2:9", "400@-1"] {
        assert!(set(&mut r, bad).is_err(), "{bad}");
    }
    assert!(r.screen.rt_ref.is_none());
}
