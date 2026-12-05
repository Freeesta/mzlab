//! The answers of one row of the table for the feature view: `row/2`, `feature-slots/1` and `kin-series/1`, read as the views of `core` read the table.
//! `row` and `slots` take the `ms2links/1` of `features.ms2_link` (empty: none), which adds the linked MS2 of the row (`mzlab_feat::ms2links::slot`).

use mzlab_core::error::Result;
use mzlab_core::idxread::ReadAt;
use mzlab_feat::row;

use super::core::{load, load_with_recipe};

/// The `row/2` of the row with `id` (`error.rowNotFound` when the table has none); `links` is the `ms2links/1` of `features.ms2_link` (empty: none).
pub fn row_json<R: ReadAt>(
    r: &mut R,
    size: u64,
    samples_json: &str,
    id: u32,
    links: &str,
) -> Result<String> {
    let (t, s) = load(r, size, samples_json)?;
    row::row_with(&t, &s, id, links)
}

/// The `feature-slots/1` of the row with `id`: what fills each slot of the feature view (`output` names the table, empty for none; `links` is the
/// `ms2links/1` of `features.ms2_link` and `pillars` the `pillars/1` of `tp.pillars`, each empty for none); the recipe of the table says the step of each source.
pub fn slots_json<R: ReadAt>(
    r: &mut R,
    size: u64,
    samples_json: &str,
    id: u32,
    output: &str,
    links: &str,
    pillars: &str,
) -> Result<String> {
    let (t, s, recipe) = load_with_recipe(r, size, samples_json)?;
    mzlab_feat::slots::slots_with(&t, &s, id, output, &recipe, links, pillars)
}

/// The `kin-series/1` of the row with `id`: area and height per condition and time, normalised, with mean, SD and n (`output` names the table, empty for none).
pub fn kinetics_json<R: ReadAt>(
    r: &mut R,
    size: u64,
    samples_json: &str,
    id: u32,
    output: &str,
) -> Result<String> {
    let (t, s) = load(r, size, samples_json)?;
    mzlab_feat::kin_series::kin_series(&t, &s, id, output)
}
