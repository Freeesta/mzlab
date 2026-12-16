//! The same test as the engine's (`mzlab-core/tests/agilent_same_mzml.rs`, included as is) against the reader of the `agilent` readers module: the
//! mzML of the synthetic `.D` must hash to the same value in both builds (#5528 step 1).
#![cfg(feature = "agilent")]

#[path = "../../mzlab-core/tests/agilent_same_mzml.rs"]
mod same;
