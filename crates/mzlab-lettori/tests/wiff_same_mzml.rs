//! The same test as the engine's (`mzlab-core/tests/wiff_same_mzml.rs`, included as is) against the reader of the `sciex` readers module: the mzML of
//! the synthetic pairs must hash to the same values in both builds (#5528 step 3).
#![cfg(feature = "sciex")]

#[path = "../../mzlab-core/tests/conv_help/mod.rs"]
mod conv_help;
#[path = "../../mzlab-core/tests/wiff_same_mzml.rs"]
mod same;
