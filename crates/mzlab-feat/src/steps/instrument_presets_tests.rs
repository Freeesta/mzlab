//! The presets named after the instrument: on `features.detect` the values of `lr` and `hr`, on the steps that match m/z the owner's tolerances, never a default
//! and never picked from the data; a plan that names one gets the tolerance in its recipe, a plan that names none keeps the recipe it had.

use super::{ORBITRAP, UNIT};
use crate::recipe::Recipe;
use crate::recipe_lr::{LR_FLOOR, LR_MIN_HEIGHT};
use crate::steps::{recipe_map, registry};
use mzlab_core::flow::{canonical, parse};
use mzlab_core::step::{find, Step};

fn preset<'a>(s: &'a Step, id: &str) -> &'a mzlab_core::step::Preset {
    s.presets.iter().find(|p| p.id == id).unwrap()
}

#[test]
fn the_detect_presets_are_the_values_of_lr_and_hr_and_never_the_default() {
    let reg = registry();
    let d = find(&reg, "features.detect").unwrap();
    let ids: Vec<&str> = d.presets.iter().map(|p| p.id).collect();
    assert_eq!(ids, ["hr", "lr", "nominal", UNIT, ORBITRAP]);
    assert_eq!(preset(d, UNIT).params, preset(d, "lr").params);
    assert_eq!(preset(d, ORBITRAP).params, preset(d, "hr").params);
    for id in [UNIT, ORBITRAP] {
        assert!(
            preset(d, id).when.resolution.is_empty(),
            "{id} is never picked from the data"
        );
    }
    assert_eq!(d.default_preset, Some("hr"));
    assert!(preset(d, UNIT).title.contains("±0.5 Da"));
    assert!(preset(d, ORBITRAP).title.contains("±5 ppm"));
}

/// The resolved parameters of a one-step plan of `step` with `preset` (none: no preset written).
fn resolved(step: &str, preset: Option<&str>) -> Vec<(String, mzlab_core::json::Value)> {
    let named = preset.map_or(String::new(), |p| format!(r#","preset":"{p}""#));
    let plan = format!(r#"{{"steps":[{{"id":"s","step":"{step}@1"{named}}}]}}"#);
    let plan = parse(plan.as_bytes()).unwrap();
    let reg = registry();
    canonical(&plan.steps[0], find(&reg, step).unwrap())
        .unwrap()
        .params
}

#[test]
fn the_tolerance_presets_write_the_owners_tolerances_and_leave_the_defaults_alone() {
    let reg = registry();
    for step in ["features.align", "features.gapfill"] {
        let s = find(&reg, step).unwrap();
        assert_eq!(s.default_preset, None, "{step}: no preset is a default");
        let none = resolved(step, None);
        assert!(
            !none.iter().any(|(k, _)| k == "tol_da"),
            "{step}: tol_da stays empty without a preset"
        );
        let unit = resolved(step, Some(UNIT));
        let tol = unit.iter().find(|(k, _)| k == "tol_da").unwrap();
        assert_eq!(tol.1.f64(), Some(0.5));
        let orbi = resolved(step, Some(ORBITRAP));
        assert_eq!(orbi, none, "{step}: ±5 ppm is the default of ppm");
        // what the plan writes (the preset's values) on the recipe the engine runs: Da on the unit axis (a negative tolerance), 5 ppm on the ppm
        // axis; a preset of the other instrument is refused (`err.flow.param.axis`), never read in the other unit
        let written = |id: &str| -> Vec<(String, mzlab_core::json::Value)> {
            preset(s, id)
                .params
                .iter()
                .map(|(k, v)| (k.to_string(), v.clone()))
                .collect()
        };
        let lr = || Recipe::lr(0.0, LR_FLOOR, LR_MIN_HEIGHT);
        let tol = |r: &Recipe| match step {
            "features.align" => r.align.ion.ppm,
            _ => r.fill.ppm,
        };
        let mut r = lr();
        recipe_map::apply(&mut r, step, &written(UNIT)).unwrap();
        assert_eq!(tol(&r), -0.5, "{step}");
        let mut r = Recipe::default();
        recipe_map::apply(&mut r, step, &written(ORBITRAP)).unwrap();
        assert_eq!(tol(&r), 5.0, "{step}");
        let (mut hr, mut ur) = (Recipe::default(), lr());
        let refused = recipe_map::apply(&mut hr, step, &written(UNIT)).unwrap_err();
        assert_eq!(refused.key, "err.flow.param.axis");
        let refused = recipe_map::apply(&mut ur, step, &written(ORBITRAP)).unwrap_err();
        assert_eq!(refused.key, "err.flow.param.axis");
    }
}
