//! Mass of an element outside the 14 of the small table of `elements` (`Zn`, `Fe`...): the most abundant isotope of the nuclide table.
//! The formula parser reads these elements too, so `Zn(HCOO)(CH3CN)2` has a mass and an isotope pattern.

use crate::elements::{mass_of, nuclide};

/// Mass of an element of the small table, else of the most abundant isotope of the nuclide table (`Zn` 63.9291).
pub fn mono_any(e: &str) -> Option<f64> {
    mass_of(e).or_else(|| nuclide(e, None).map(|x| x.1))
}

#[cfg(test)]
mod tests {
    use crate::elements::{mass, parse_formula};

    #[test]
    fn a_metal_and_nested_groups_are_read() {
        let f = parse_formula("zn(hcoo)(ch3cn)2").unwrap();
        assert_eq!(f[0], ("Zn".to_string(), 1));
        assert!(parse_formula("Zn(HCOO").is_err() && parse_formula("Xx2").is_err());
        assert!((mass(&f) - 190.9799).abs() < 1e-3);
    }
}
