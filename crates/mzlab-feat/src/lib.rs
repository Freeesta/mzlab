//! Feature detection of mzLab: ion traces of the MS1 peaks of one file, in slabs of m/z read from the `.mzidx`.
//! `trace::detect` is the detection of mzFinder; `table::FileFeatures` is its result.
//! `family::build_families` joins isotopologues, adducts and in-source fragments of the same ion into families.
//! `pipeline::analyse` adds the quality of every peak (`quality`), the isotopologues (`isotopes`) and the MS2 with purity (`ms2`).

#![forbid(unsafe_code)]
pub mod adap_peak;
pub mod adducts;
pub mod align;
pub mod align_mzmine;
mod aligned;
mod aligned_meta;
mod aligned_ops;
mod aligned_perm;
#[cfg(feature = "attributio")]
pub mod attributio;
pub mod axis;
pub mod blank_subtract;
pub mod broad;
pub mod broad_blank;
mod broad_front;
pub mod broad_gt;
pub mod centwave;
mod channels;
#[cfg(feature = "chem")]
pub mod chem;
pub mod classes;
pub mod companions;
pub mod deconvolve;
pub mod detect_route;
pub mod dia;
pub mod drift;
pub mod evid;
pub mod export;
#[cfg(any(feature = "legacy", feature = "interp"))]
pub mod contaminant;
#[cfg(any(feature = "legacy", feature = "interp"))]
pub mod export_inclusion;
#[cfg(feature = "interp")]
pub mod export_inclusion_tp;
pub mod export_ms;
pub mod export_mztab;
pub mod export_write;
pub mod facts;
pub mod famalign;
pub mod family;
pub mod famrecord;
pub mod filters;
#[cfg(any(feature = "legacy", feature = "interp"))]
pub mod finder_base;
pub mod filters_blank;
pub mod filters_nts;
pub mod flow_drift;
pub mod flow_export_annot;
#[cfg(feature = "untargeted")]
pub mod flow_formula_ms1;
#[cfg(feature = "flow_formula")]
pub mod flow_formula_ms2;
#[cfg(feature = "flow_formula")]
pub mod flow_insilico;
pub mod flow_level;
pub mod flow_ms2;
pub mod flow_ms2_index;
mod flow_src;
pub mod flow_suspects;
#[cfg(feature = "attributio")]
pub mod flow_regulatory;
#[cfg(all(feature = "attributio", any(feature = "record", feature = "crippen")))]
pub mod flow_rtpredict;
#[cfg(feature = "attributio")]
pub mod normative;
pub mod flow_screen_suspects;
pub mod flow_compare;
pub mod flow_kinetic_class;
mod flow_kinetic_class_cells;
pub mod flow_stat;
pub mod gapfill;
pub mod groups;
pub mod hypo;
pub mod iimn;
pub mod import;
#[cfg(feature = "interp")]
pub mod interp;
pub mod ionnet;
pub mod isotopes;
pub mod kin_decay;
pub mod kinetic;
#[cfg(feature = "legacy")]
pub mod legacy;
pub mod lists;
mod lrnoise;
pub mod lrscreen;
mod lrscreen_dedup;
pub mod lrscreen_offset;
pub mod lrscreen_recenter;
pub mod massacc;
pub mod methods;
pub mod mrm;
#[cfg(feature = "figura")]
pub mod msnfigure;
pub mod ms2;
pub mod ms2spec;
pub mod nature;
pub mod nominal_hint;
pub mod norm;
mod histbin;
pub mod pair;
pub mod polarity_pair;
#[cfg(feature = "chem")]
pub mod parent;
pub mod parent_formula;
pub mod params;
pub mod params_drift;
pub mod params_height;
pub mod params_unit;
pub mod pipeline;
mod pipeline_steps;
#[cfg(any(feature = "legacy", feature = "interp"))]
pub mod polpair;
mod post;
pub mod prof;
mod prog;
pub mod qc;
pub mod quality;
pub mod quant_targets;
pub mod recipe;
mod recipe_lr;
pub mod regulatory;
pub mod report;
pub mod resolve;
pub mod netarcs;
#[cfg(any(feature = "legacy", feature = "interp"))]
pub mod network;
pub mod row;
pub mod rowlook;
pub mod rowident;
pub mod rowmeta;
pub mod rowset;
pub mod slots;
pub mod rtmap;
pub mod rtwarp;
pub mod runorder;
pub mod samples;
pub mod series;
pub mod series_parent;
mod slab_cuts;
pub mod slabs;
pub mod spill;
pub use mzlab_core::sortc;
pub use recipe_lr::NOMINAL_GRID_TOUCH;
/// The evidence words of a cell (detected, forced, filled, absent), shared by every output that reports a value per file.
pub use aligned::{evidence_word, EVIDENCE};
mod chunked;
pub mod value_state;
pub mod plausible;
pub mod stat;
pub mod steps;
pub mod store;
mod store_base;
mod store_read;
pub mod tables;
pub mod suspects;
pub mod suspects_listings;
mod sweep;
pub mod tabcheck;
pub mod table;
pub mod target;
pub mod tp;
mod tp_block;
pub mod transitions;
pub mod trace;
mod trace_base;
mod trace_params;
mod transf_base;
pub mod trace_estimate;
mod trace_text;
pub mod union;
#[cfg(feature = "untargeted")]
pub mod untargeted;
pub mod uv_bands;
pub mod uv_text;
pub mod view;
pub mod view_table;
pub mod weakfile;

/// Version of the feature table and of the rules that produce it (changes when the output of `detect` changes).
pub const FEAT_VERSION: u32 = 3;

/// Version of this crate (the one the gate of quality `cancello.json` names): it changes when the output of the pipeline may change.
pub const CRATE_VERSION: &str = env!("CARGO_PKG_VERSION");
