//! Geometry gate for the Fukui kernel: a 3D molfile becomes the atom list of `fukui`, or a refusal that names the reason.
//! Atom ids are the 1-based record order, so charges from any solver map back to the file. Nothing is repaired or guessed.

use super::fukui::Atom;
use mzlab_mol::Mol;

/// Heaviest element with GFN2 parameters (Rn).
const MAX_Z: u16 = 86;
/// Bonded atoms outside this range (angstrom) mean a wrong bond or a wrong unit.
const BOND_RANGE: (f64, f64) = (0.6, 3.2);
/// Non-bonded atoms closer than this overlap.
const CLASH: f64 = 0.5;

#[derive(Debug, PartialEq)]
pub(super) enum Error {
    Parse,
    /// More than one connected piece: charges and spin would be ambiguous.
    Mixture,
    /// No coordinates, or all atoms in the plane z = 0 (a 2D drawing).
    NotThreeD,
    /// Implicit hydrogens: the 3D record must list every H as an atom.
    ImplicitHydrogen(u32),
    /// Charged atoms that do not sum to zero, or unpaired electrons: the neutral reference must be a closed shell.
    NotNeutralClosedShell,
    UnsupportedElement(u32),
    /// Atom (1-based) with a bond length outside the plausible range.
    BondLength(u32),
    Overlap(u32),
    NonFinite,
    /// More than one SDF record: the atom map would be ambiguous.
    SeveralRecords,
    /// Atom (1-based) whose hydrogen count or charge is not that of a neutral closed-shell form (wrong protonation, zwitterion).
    Protonation(u32),
    /// Atom (1-based) of a stereo centre or double bond that the coordinates do not fix (flat centre, twisted double bond).
    StereoAmbiguous(u32),
}

#[cfg_attr(
    not(test),
    expect(dead_code, reason = "Internal until the solver adapter is available")
)]
pub(super) fn prepare(molfile: &str) -> Result<Vec<Atom>, Error> {
    let records = molfile
        .split("$$$$")
        .filter(|r| !r.trim().is_empty())
        .count();
    if records > 1 {
        return Err(Error::SeveralRecords);
    }
    let mol = Mol::from_molfile(molfile).map_err(|_| Error::Parse)?;
    if mol.piece_members().len() > 1 {
        return Err(Error::Mixture);
    }
    let xyz: Vec<[f64; 3]> = match &mol.coords {
        Some(c) if c.dim == 3 && c.xy.len() == mol.atoms.len() => {
            c.xy.iter().map(|r| [r[0], r[1], r[2]]).collect()
        }
        _ => return Err(Error::NotThreeD),
    };
    if xyz.iter().flatten().any(|v| !v.is_finite()) {
        return Err(Error::NonFinite);
    }
    let mut out = Vec::with_capacity(mol.atoms.len());
    let mut charge = 0_i32;
    for (i, a) in mol.atoms.iter().enumerate() {
        let id = i as u32 + 1;
        if a.h > 0 {
            return Err(Error::ImplicitHydrogen(id));
        }
        if a.rad > 0 {
            return Err(Error::NotNeutralClosedShell);
        }
        charge += i32::from(a.chg);
        let z = mzlab_mol::atomic_number(&a.el)
            .filter(|z| (1..=MAX_Z).contains(z))
            .ok_or(Error::UnsupportedElement(id))?;
        out.push(Atom {
            id,
            atomic_number: z as u8,
            xyz_angstrom: xyz[i],
        });
    }
    if charge != 0 {
        return Err(Error::NotNeutralClosedShell);
    }
    let dist = |i: usize, j: usize| {
        let (p, q) = (xyz[i], xyz[j]);
        ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2)).sqrt()
    };
    for b in &mol.bonds {
        let d = dist(b.a as usize, b.b as usize);
        if d < BOND_RANGE.0 || d > BOND_RANGE.1 {
            return Err(Error::BondLength(b.a + 1));
        }
    }
    for i in 0..xyz.len() {
        for j in i + 1..xyz.len() {
            if dist(i, j) < CLASH {
                return Err(Error::Overlap(i as u32 + 1));
            }
        }
    }
    super::fukui_3d_chem::check(&mol, &xyz)?;
    Ok(out)
}

#[cfg(test)]
#[path = "fukui_3d_tests.rs"]
mod tests;
