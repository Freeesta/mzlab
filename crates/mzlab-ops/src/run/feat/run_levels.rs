//! The recipe of a file or of a Flow run: the default one of the crate on the index, with the floor and the minimum height of a unit-resolution file measured on it
//! (`recipe_for`, `recipe_for_estimated`, `recipe_of_layers`) or the constants of the unit profile (`*_fixed`: the Dig and the product screening).

use mzlab_core::error::Result;
use mzlab_core::flow::Layer;
use mzlab_core::idxread::{Index, ReadAt};
use mzlab_feat::lrscreen;
use mzlab_feat::recipe::Recipe;

use super::{apply_layers, layers_in, recipe_on};

/// `recipe_from_json` on the recipe that fits the index: the default one for high resolution, the unit-resolution one (m/z axis in Da) otherwise, with the floor and the minimum height measured on the file (`Recipe::for_index_measured_in`). A `"layers"` key (`layers_from_json`) switches to the recipe of a Flow run: the estimated one of `recipe_of_layers`, then the layers on top of the other keys.
pub fn recipe_for<R: ReadAt>(text: &str, index: &mut Index<R>) -> Result<Recipe> {
    recipe_for_levels(text, index, !fixed_levels(text))
}

/// The recipe text asks for the constants (`"levels":"fixed"`): the Dig and the TP screening of the page write it, so the app, the site and the native example agree.
fn fixed_levels(text: &str) -> bool {
    mzlab_core::json::parse(text.as_bytes())
        .ok()
        .and_then(|v| v.get("levels").and_then(|l| l.str().map(|s| s == "fixed")))
        .unwrap_or(false)
}

/// `recipe_for` with the constants of the unit profile in place of the measured levels: the recipe of the Dig and of the transformation-product screening, where a
/// weak product would fall under a measured height.
pub fn recipe_for_fixed<R: ReadAt>(text: &str, index: &mut Index<R>) -> Result<Recipe> {
    recipe_for_levels(text, index, false)
}

fn recipe_for_levels<R: ReadAt>(
    text: &str,
    index: &mut Index<R>,
    measured: bool,
) -> Result<Recipe> {
    let Some(layers) = layers_in(text)? else {
        let pol = Recipe::default().detect.polarity;
        let base = if measured {
            Recipe::for_index_measured_in(index, pol)?
        } else {
            Recipe::for_index(index)?
        };
        return recipe_on(text, base).and_then(|r| lrscreen::adjusted(index, r));
    };
    let mut r = recipe_on(text, estimated_base(index, measured)?)?;
    apply_layers(&mut r, &layers)?;
    lrscreen::adjusted(index, r)
}

fn estimated_base<R: ReadAt>(index: &mut Index<R>, measured: bool) -> Result<Recipe> {
    let pol = Recipe::default().detect.polarity;
    if measured {
        Recipe::for_index_estimated_measured_in(index, pol)
    } else {
        Recipe::for_index_estimated(index)
    }
}

/// `recipe_for` with the minimum height estimated from the noise of the file (`Recipe::for_index_estimated`): the recipe of the Flow steps.
pub fn recipe_for_estimated<R: ReadAt>(text: &str, index: &mut Index<R>) -> Result<Recipe> {
    recipe_on(text, estimated_base(index, true)?)
}

/// The recipe of a Flow run: the one of the panel on the first index, then the parameters of each feature step in order (`steps::recipe_map`). The native
/// `flow run` and the browser runner both build it here, so the same plan gives the same bytes.
pub fn recipe_of_layers<R: ReadAt>(first: &mut Index<R>, layers: &[Layer]) -> Result<Recipe> {
    recipe_of_layers_levels(first, layers, true)
}

/// `recipe_of_layers` with the constants of the unit profile (the Dig and the product screening of a plan).
pub fn recipe_of_layers_fixed<R: ReadAt>(first: &mut Index<R>, layers: &[Layer]) -> Result<Recipe> {
    recipe_of_layers_levels(first, layers, false)
}

pub(super) fn recipe_of_layers_levels<R: ReadAt>(
    first: &mut Index<R>,
    layers: &[Layer],
    measured: bool,
) -> Result<Recipe> {
    let mut r = recipe_on("", estimated_base(first, measured)?)?;
    apply_layers(&mut r, layers)?;
    lrscreen::adjusted(first, r)
}
