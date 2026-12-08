//! The profile `lr` of the recipe: the same pipeline on the unit axis (low-resolution full scan of a triple quadrupole). The index says which profile
//! a file needs (`Index::hr1`); every tolerance of m/z is in Da (`axis::da`), the lobes of the Fourier transform are not looked for, the isotopes
//! are only a +1 registration and the +2 step of Cl/Br, the families have the nominal steps of the adducts and the losses.

use mzlab_core::error::Result;
use mzlab_core::idxread::{Index, ReadAt};

use crate::axis::{da, estimate_defect, MassAxis, LR_TOL, LR_TRACE};
use crate::recipe::Recipe;
use crate::trace::Params;

/// Noise floor and minimum height of the unit profile (counts per second of a triple quadrupole); the preview proposes the ones of each file.
pub const LR_FLOOR: f64 = 3e3;
pub const LR_MIN_HEIGHT: f64 = 7e3;
/// Noise gates of the unit recipe of a file (`lrnoise`): the lowest apex over the noise of the flanks (the usual limit of detection) and the narrowest row
/// kept, as a share of the typical peak width of the file. The width gate is off: on the real series of the demo it drops a documented product whose
/// peak is sharp, so it is a choice of the user (`min_width` of `features.detect`).
pub const LR_MIN_WIDTH: f64 = 0.0;
pub const LR_MIN_SNR: f64 = 3.0;
/// The `nominal` preset of `features.detect`: low-mass products of a triple quadrupole sit at a few thousand counts per second, under the `lr` height, and the centroid of
/// an ion scatters by 0.1-0.2 Da, past the default reach of the grid merge. Floor and height are a third and 0.36 of the `lr` ones; a lower floor lets noise rows in.
pub const NOMINAL_FLOOR: f64 = 1e3;
pub const NOMINAL_MIN_HEIGHT: f64 = 2.5e3;
pub const NOMINAL_GRID_TOUCH: f64 = 0.25;
/// Width of the bins of the comparison of two MS2 spectra at unit resolution, m/z.
const LR_MS2_BIN: f64 = 0.5;

impl Params {
    /// Detection on the unit axis with the mass defect `defect` of the file.
    pub fn lr(defect: f64) -> Params {
        Params {
            floor: LR_FLOOR,
            min_height: LR_MIN_HEIGHT,
            axis: MassAxis::Da { defect },
            ..Params::default()
        }
    }
}

impl Recipe {
    /// The recipe of the unit profile: `defect`, `floor` and `min_height` come from the preview of the file.
    pub fn lr(defect: f64, floor: f64, min_height: f64) -> Recipe {
        let mut r = Recipe {
            detect: Params {
                floor,
                min_height,
                ..Params::lr(defect)
            },
            ..Recipe::default()
        };
        // the evidence for window and wide is high resolution; the unit profile keeps the channel area (not the `xic` default of the high-resolution recipe) and the strict stitch
        r.detect.stitch_wide = false;
        r.steps.quality.area_window = false;
        r.steps.quality.area_xic = false;
        r.fill.xic = false;
        r.steps.quality.window_ppm = da(LR_TRACE);
        r.steps.resolve.window_ppm = da(LR_TRACE);
        r.steps.resolve.bin = LR_MS2_BIN;
        r.steps.iso.tol_ppm = da(LR_TOL);
        r.steps.iso.max_charge = 1;
        r.steps.ms2.tol_ppm = da(LR_TOL);
        r.steps.ms2.default_half_window = 0.5;
        r.fam.trace_ppm = da(LR_TRACE);
        r.fam.rules.ppm = 0.0;
        r.fam.rules.abs_da = LR_TOL;
        r.align.ion.ppm = da(LR_TOL);
        r.align.ion.max_ppm_span = da(2.0 * LR_TOL);
        r.rt.crowd_ppm = da(LR_TOL);
        r.rt.min_height = min_height;
        r.fill.ppm = da(LR_TOL);
        r.fill.floor = floor;
        r
    }

    /// The `nominal` profile on a unit-axis recipe (the values of the preset `nominal` of `features.detect`; a test keeps the two equal): a lower floor and height for low-mass
    /// products and a wider grid merge. A high-resolution recipe is left alone and `false` says so; `preset` keeps the ask either way, for the report.
    pub fn nominal(&mut self) -> bool {
        self.preset = Some("nominal");
        if !self.detect.axis.is_da() {
            return false;
        }
        self.detect.floor = NOMINAL_FLOOR;
        self.detect.min_height = NOMINAL_MIN_HEIGHT;
        self.detect.min_snr = LR_MIN_SNR;
        self.detect.grid_touch = NOMINAL_GRID_TOUCH;
        true
    }

    /// The recipe the data of an index need: the default one at high resolution, the unit profile (mass defect measured here) otherwise.
    pub fn for_index<R: ReadAt>(index: &mut Index<R>) -> Result<Recipe> {
        Recipe::for_index_in(index, Recipe::default().detect.polarity)
    }

    /// `for_index` on the MS1 scans of `polarity` (None = all), the polarity the recipe then detects in.
    pub fn for_index_in<R: ReadAt>(index: &mut Index<R>, polarity: Option<i8>) -> Result<Recipe> {
        let mut base = Recipe::default();
        base.detect.polarity = polarity;
        let Some(si) = index.section_of(1, polarity) else {
            return Ok(base);
        };
        if index.hr1() {
            return Ok(base);
        }
        let defect = estimate_defect(index, si, LR_FLOOR)?.unwrap_or(0.0);
        // floor and minimum height are measured on the file's own intensities (what `estimate` proposes); without a noise lump the constants stay
        let levels = crate::params_height::unit_levels(index, si, is_profile(index, si))?;
        let (floor, min_height) = levels
            .as_ref()
            .map_or((LR_FLOOR, LR_MIN_HEIGHT), |l| (l.floor, l.min_height));
        let mut r = Recipe::lr(defect, floor, min_height);
        if let Some(l) = &levels {
            r.min_height_basis = Some((l.noise.mode, l.noise.sigma));
            r.floor_basis = Some((l.noise.mode, l.noise.sigma, l.sigmas));
        }
        r.detect.polarity = polarity;
        r.detect.min_width = LR_MIN_WIDTH;
        r.detect.min_snr = LR_MIN_SNR;
        Ok(r)
    }

    /// `for_index` with the minimum height of a high-resolution file estimated from its noise (10 times the mode of the noise lump, to two figures, never
    /// below the default; `min_height_basis` keeps the lump). Used by the Flow steps; an explicit value of the plan replaces it afterwards.
    pub fn for_index_estimated<R: ReadAt>(index: &mut Index<R>) -> Result<Recipe> {
        Recipe::for_index_estimated_in(index, Recipe::default().detect.polarity)
    }

    /// `for_index_estimated` on the MS1 scans of `polarity` (`features.estimate` on a negative file).
    pub fn for_index_estimated_in<R: ReadAt>(
        index: &mut Index<R>,
        polarity: Option<i8>,
    ) -> Result<Recipe> {
        let mut r = Recipe::for_index_in(index, polarity)?;
        if index.hr1()
            && let Some(si) = index.section_of(1, r.detect.polarity)
            && let Some((h, n)) = crate::params_height::estimated_min_height(index, si)?
            && h != r.detect.min_height
        {
            r.detect.min_height = h;
            r.min_height_basis = Some((n.mode, n.sigma));
        }
        Ok(r)
    }
}

/// Scans looked at to tell a profile file from a centroided one.
const PROBE_SCANS: usize = 50;

/// Whether the MS1 scans of section `si` are mostly profile: at a profile peak the floor is per point, the mode of the noise lump (a peak is many points and the
/// 3 sigma floor made for one centroid per peak cuts its flanks, rows split or lost); the intensity of a centroid is an area and takes the 3 sigma floor.
fn is_profile<R: ReadAt>(index: &Index<R>, si: usize) -> bool {
    let level = index.sections[si].level;
    let mut seen = index
        .scans
        .iter()
        .filter(|s| s.level == level)
        .take(PROBE_SCANS);
    let (n, profile) = seen
        .by_ref()
        .fold((0, 0), |(n, p), s| (n + 1, p + usize::from(s.profile)));
    n > 0 && 2 * profile >= n
}
