//! Detection of the features from the raw data after the algorithms of mzmine 3.9.0 (feature `untargeted`). One module per stage; each opens with the
//! attribution of the Java file it was rewritten from (MIT, (c) 2004-2022 The mzmine Development Team; source read at the tag `v3.9.0`; licence line in
//! `THIRD-PARTY-LICENSES.md`). Here: `isofinder` (isotope pattern of a feature from its spectrum, mzmine 4.10.90), `arpls` (baseline, mzmine 4.10.90), `localmax` (local-maximum mass detector), `smooth` (Gaussian and Savitzky-Golay smoothing), `join` (join aligner), `gapfill` (peak finder that fills the empty cells), `table` (the result as the `Aligned` table), `flow` (the algorithm `adap_localmin` of `features.detect`), `flow_align` (the algorithms `join` of `features.align` and `peak_finder` of `features.gapfill`), `flow_iso` and `flow_isofinder` (the isotope groupings `grouper` and `finder` of `features.detect`), `isotopes` (isotope groups per ion), `ident` (families and identities as signs), `to_attributio` (the table as the input of the cascade of Attributio, kept in `attributio::from_untargeted`) and `pipeline` (the stages in one run).

pub mod adap;
pub mod arpls;
pub mod flow;
pub mod flow_align;
pub mod flow_iso;
pub mod flow_isofinder;
pub mod formula_id;
pub mod gapfill;
pub mod ident;
pub mod isofinder;
pub mod isotopes;
pub mod join;
pub mod localmax;
mod mixed;
pub mod pipeline;
mod pipeline_stream;
pub mod resolve;
pub mod smooth;
pub mod table;
/// The old path of `attributio::from_untargeted`, which lives in the attribution engine so that `untargeted` does not depend on it.
#[cfg(feature = "attributio")]
pub use crate::attributio::from_untargeted as to_attributio;

/// One feature of one file in the units of mzmine: RT and its range in minutes, `area` in intensity x minutes (`table::to_aligned` converts it to
/// counts x seconds). `filled` marks a feature estimated by the gap filler (mzmine `ESTIMATED`) rather than detected.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Feature {
    pub mz: f64,
    pub rt: f64,
    pub rt_start: f64,
    pub rt_end: f64,
    pub height: f64,
    pub area: f64,
    pub filled: bool,
    /// Found by the broad-band pass; written as `REASON_BROAD` in the table of the file.
    pub broad: bool,
    /// Position of the apex scan and the first and last scan of the peak in the MS1 section; 0 for a filled cell (the gap filler has no scans).
    pub apex: u32,
    pub scan_lo: u32,
    pub scan_hi: u32,
    /// Points with a signal between the limits.
    pub npts: u16,
    /// Height over the noise of the bridge (broad bands only; 0 where the resolver has no noise estimate) and half-height width in scans (broad bands only).
    pub snr: f32,
    pub fwhm: f32,
}
