//! Vertical condensed Fukui indices for a closed-shell neutral and its two doublet ions.
//! Full-precision atomic charges, including explicit H, depend on the electronic method,
//! population analysis and environment. The sum rules check charge balance only.

use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Atom {
    pub id: u32,
    pub atomic_number: u8,
    pub xyz_angstrom: [f64; 3],
}

#[derive(Clone, Copy)]
pub(super) struct State<'a> {
    /// Geometry in exactly the order of the solver's atomic charges.
    pub atoms: &'a [Atom],
    /// Includes solver version, settings and population convention.
    pub method: &'a str,
    /// Explicit even for a gas-phase calculation.
    pub environment: &'a str,
    pub charge: i8,
    pub unpaired: u8,
    pub converged: bool,
    pub hartree: f64,
    pub charges: &'a [f64],
}

/// The payload identifies the expected molecular charge of the failing state.
#[derive(Debug, PartialEq)]
pub(super) enum Error {
    ElectronicState(i8),
    Geometry(i8),
    Protocol(i8),
    Unconverged(i8),
    NonFinite(i8),
    ChargeSum(i8),
    IndexSum,
}

// Absolute tolerance in elementary charges for unrounded solver output.
const TOL: f64 = 1e-8;

fn validate(states: &[State<'_>; 3]) -> Result<(), Error> {
    let reference = states[0];
    let mut ids = BTreeSet::new();
    if reference.atoms.is_empty()
        || reference.atoms.iter().any(|a| {
            !ids.insert(a.id)
                || !(1..=118).contains(&a.atomic_number)
                || !a.xyz_angstrom.iter().all(|x| x.is_finite())
        })
    {
        return Err(Error::Geometry(0));
    }
    // Even electron count is necessary for the neutral singlet.
    let odd_atoms = reference
        .atoms
        .iter()
        .filter(|a| a.atomic_number % 2 == 1)
        .count();
    if !odd_atoms.is_multiple_of(2) {
        return Err(Error::ElectronicState(0));
    }
    for (state, expected) in states.iter().zip([0_i8, 1, -1]) {
        if state.charge != expected || state.unpaired != expected.unsigned_abs() {
            return Err(Error::ElectronicState(expected));
        }
        if state.atoms != reference.atoms || state.charges.len() != reference.atoms.len() {
            return Err(Error::Geometry(expected));
        }
        if state.method.trim().is_empty()
            || state.environment.trim().is_empty()
            || state.method != reference.method
            || state.environment != reference.environment
        {
            return Err(Error::Protocol(expected));
        }
        if !state.converged {
            return Err(Error::Unconverged(expected));
        }
        if !state.hartree.is_finite() || state.charges.iter().any(|q| !q.is_finite()) {
            return Err(Error::NonFinite(expected));
        }
        if (state.charges.iter().sum::<f64>() - f64::from(expected)).abs() > TOL {
            return Err(Error::ChargeSum(expected));
        }
    }
    Ok(())
}

/// Charges printed with `decimals` decimals (the xTB `charges` file has 8) can miss the state's total charge by half a unit of the last
/// decimal per atom, more than `TOL`. Share the residual evenly over the atoms; refuse a residual that rounding cannot explain.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "Internal until the solver adapter is available")
)]
pub(super) fn share_rounding_residual(
    q: &[f64],
    total: i8,
    decimals: i32,
) -> Result<Vec<f64>, Error> {
    let residual = q.iter().sum::<f64>() - f64::from(total);
    let limit = q.len() as f64 * 0.5 * 10f64.powi(-decimals);
    if q.is_empty() || !residual.is_finite() || residual.abs() > limit * (1.0 + 1e-9) {
        return Err(Error::ChargeSum(total));
    }
    let shift = residual / q.len() as f64;
    Ok(q.iter().map(|x| x - shift).collect())
}

/// Input: neutral, cation, anion. Output: signed `[f+, f−, f⁰]` rows in input atom order.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "Internal until the solver adapter is available")
)]
pub(super) fn condensed(states: [State<'_>; 3]) -> Result<Vec<[f64; 3]>, Error> {
    validate(&states)?;
    let [neutral, cation, anion] = states;
    let count = neutral.atoms.len();
    let mut totals = [0.0; 3];
    let mut rows = Vec::with_capacity(count);
    for i in 0..count {
        let n = neutral.charges[i];
        let c = cation.charges[i];
        let a = anion.charges[i];
        // Gaining an electron decreases q. The neutral cancels in (f+ + f−) / 2.
        let row = [n - a, c - n, (c - a) * 0.5];
        for (total, value) in totals.iter_mut().zip(row) {
            *total += value;
        }
        rows.push(row);
    }
    if totals
        .iter()
        .any(|t| !t.is_finite() || (t - 1.0).abs() > 2.0 * TOL)
    {
        return Err(Error::IndexSum);
    }
    Ok(rows)
}

#[cfg(test)]
const H: Atom = Atom {
    id: 8,
    atomic_number: 1,
    xyz_angstrom: [0.0, 0.0, 0.0],
};
#[cfg(test)]
const F: Atom = Atom {
    id: 3,
    atomic_number: 9,
    xyz_angstrom: [0.0, 0.0, 0.92],
};

#[cfg(test)]
fn example() -> [State<'static>; 3] {
    let neutral = State {
        atoms: &[H, F],
        method: "synthetic",
        environment: "gas",
        charge: 0,
        unpaired: 0,
        converged: true,
        hartree: -1.0,
        charges: &[0.25, -0.25],
    };
    let cation = State {
        charge: 1,
        unpaired: 1,
        charges: &[0.5, 0.5],
        ..neutral
    };
    let anion = State {
        charge: -1,
        charges: &[0.5, -1.5],
        ..cation
    };
    [neutral, cation, anion]
}

#[test]
fn keeps_hydrogen_and_negative_values_without_rescaling() {
    let rows = condensed(example()).unwrap();
    assert_eq!(rows, [[-0.25, 0.25, 0.0], [1.25, 0.75, 1.0]]);
    for (h, f) in rows[0].iter().zip(rows[1]) {
        assert_eq!(h + f, 1.0);
    }
}

#[test]
fn permuting_all_states_permutes_rows() {
    let mut states = example();
    let mut expected = condensed(states).unwrap();
    for state in &mut states {
        state.atoms = &[F, H];
    }
    states[0].charges = &[-0.25, 0.25];
    states[2].charges = &[-1.5, 0.5];
    expected.reverse();
    assert_eq!(condensed(states).unwrap(), expected);
}

#[cfg(test)]
fn reject(change: impl FnOnce(&mut [State<'static>; 3]), error: Error) {
    let mut states = example();
    change(&mut states);
    assert_eq!(condensed(states), Err(error));
}

#[test]
fn rejects_wrong_electronic_state_or_protocol() {
    reject(|s| s.swap(1, 2), Error::ElectronicState(1));
    reject(|s| s[0].charge = 1, Error::ElectronicState(0));
    reject(|s| s[0].unpaired = 2, Error::ElectronicState(0));
    reject(|s| s[2].unpaired = 0, Error::ElectronicState(-1));
    reject(|s| s[0].atoms = &[H], Error::ElectronicState(0));
    reject(|s| s[1].method = "other", Error::Protocol(1));
    reject(|s| s[2].environment = "water", Error::Protocol(-1));
    reject(|s| s[0].method = " ", Error::Protocol(0));
    reject(|s| s[0].environment = "", Error::Protocol(0));
}

#[test]
fn rejects_invalid_or_mismatched_geometry() {
    const MOVED: Atom = Atom {
        xyz_angstrom: [0.0, 0.0, 0.1],
        ..H
    };
    const INVALID: Atom = Atom {
        xyz_angstrom: [0.0, f64::NAN, 0.0],
        ..H
    };
    reject(|s| s[0].atoms = &[], Error::Geometry(0));
    reject(|s| s[0].atoms = &[H, H], Error::Geometry(0));
    reject(|s| s[0].atoms = &[INVALID, F], Error::Geometry(0));
    reject(|s| s[1].atoms = &[MOVED, F], Error::Geometry(1));
    reject(|s| s[2].atoms = &[F, H], Error::Geometry(-1));
    reject(|s| s[1].charges = &[1.0], Error::Geometry(1));
}

#[test]
fn rejects_failed_or_unbalanced_calculations() {
    reject(|s| s[2].converged = false, Error::Unconverged(-1));
    reject(|s| s[1].hartree = f64::INFINITY, Error::NonFinite(1));
    reject(|s| s[0].charges = &[f64::NAN, 0.0], Error::NonFinite(0));
    reject(|s| s[2].charges = &[0.5, -1.49], Error::ChargeSum(-1));
}

#[test]
fn checks_index_totals_even_if_charge_totals_pass() {
    let mut states = example();
    states[0].charges = &[f64::MAX, -f64::MAX];
    assert_eq!(condensed(states), Err(Error::IndexSum));
}

#[test]
fn shares_a_rounding_residual_but_refuses_a_real_error() {
    // Three atoms rounded to 8 decimals: the second set misses the total by 5e-8, above the 1.5e-8 that rounding allows.
    let ok = share_rounding_residual(&[0.33333333, 0.33333333, 0.33333334], 1, 8).unwrap();
    assert!((ok.iter().sum::<f64>() - 1.0).abs() < 1e-12);
    assert!(ok.iter().all(|x| (x - 0.33333333).abs() < 1e-8));
    assert_eq!(
        share_rounding_residual(&[0.33333334, 0.33333334, 0.33333338], 1, 8),
        Err(Error::ChargeSum(1))
    );
    assert_eq!(share_rounding_residual(&[], 0, 8), Err(Error::ChargeSum(0)));
    assert_eq!(
        share_rounding_residual(&[f64::NAN, 0.0], 0, 8),
        Err(Error::ChargeSum(0))
    );
}
