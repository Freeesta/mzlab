//! Formulas with elements outside the 14 of the small mass table of `elements` (`Zn(HCOO)(CH3CN)2`): the reading of the isotope pattern and of the mass of a
//! formula, and the lenient element counts. A pair of letters is added only where it cannot collide with the Python reading (`Co` stays `CO`, `Fe` stays `FE`).

use crate::elements::{mass_of, nuclide, parse_with, Formula};
use crate::error::Result;

/// Lenient element counts of a formula text, for reading what other tools wrote (`C9H10N2O` and `N2OC9H10` are equal).
/// Anything that is not an element symbol (charge signs, brackets, spaces) is skipped, a missing or unreadable count (too many
/// digits for `u64`) is 1, repeated symbols add up, and symbols are not checked against the element table.
pub fn parse_formula_lenient(s: &str) -> std::collections::BTreeMap<String, u64> {
    let b = s.as_bytes();
    let mut d = std::collections::BTreeMap::new();
    let mut i = 0;
    while i < b.len() {
        if !b[i].is_ascii_uppercase() {
            i += 1;
            continue;
        }
        let mut j = i + 1;
        if j < b.len() && b[j].is_ascii_lowercase() {
            j += 1;
        }
        let k = j;
        while j < b.len() && b[j].is_ascii_digit() {
            j += 1;
        }
        let n = s[k..j].parse().unwrap_or(1);
        let c = d.entry(s[i..k].to_string()).or_insert(0u64);
        *c = c.saturating_add(n);
        i = j;
    }
    d
}

/// `parse_formula` that also reads `Zn`, `Mg`, `Mn`, `Al`, `As`, `Li`...: elements of the nuclide table whose first letter is no element alone.
pub fn parse_formula_any(s: &str) -> Result<Formula> {
    parse_with(s, &|e| {
        mass_of(e).is_some()
            || (nuclide(e, None).is_some() && (e.len() == 1 || mass_of(&e[..1]).is_none()))
    })
}

/// Mass of an element of the small table, else of the most abundant isotope of the nuclide table (`Zn` 63.9291).
pub fn mono_any(e: &str) -> Option<f64> {
    mass_of(e).or_else(|| nuclide(e, None).map(|x| x.1))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::{mass, parse_formula};

    #[test]
    fn a_metal_and_nested_groups_are_read() {
        let f = parse_formula_any("zn(hcoo)(ch3cn)2").unwrap();
        assert_eq!(f[0], ("Zn".to_string(), 1));
        assert!(parse_formula_any("Zn(HCOO").is_err() && parse_formula_any("Xx2").is_err());
        assert!((mass(&f) - 190.9799).abs() < 1e-3);
        // the strict reading, and the Python one of an ambiguous pair, are unchanged
        assert!(parse_formula("Zn").is_err());
        assert_eq!(
            parse_formula_any("Co").unwrap(),
            parse_formula("Co").unwrap()
        );
    }
}
