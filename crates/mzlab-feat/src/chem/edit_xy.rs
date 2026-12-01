//! `atoms.xy` of the edit patch: sets the 2D position of several atoms in one operation. Units are in the key like every other op: `xy` is in
//! bond lengths (1.0 = 1.5 angstrom), `xy_a` in angstrom (the scene's `x_a`,`y_a`), never both. The exact inverse is the same operation in
//! `xy_a` carrying the positions the scene showed before.

use mzlab_core::error::Result;
use mzlab_core::json::Value;

use super::draw::MAX_ATOMS;
use super::edit::Ed;
use super::edit_op::{r4, Op, BOND_A};

impl Ed {
    /// `atoms` and one of `xy` / `xy_a` (`[[x,y],...]`) of the same length: each atom goes to its point, in angstrom rounded to 4 decimals.
    #[inline(never)]
    pub(super) fn atoms_xy(&mut self, op: &Op) -> Result<()> {
        op.only(&["atoms", "xy", "xy_a"])?;
        let atoms = op.ids("atoms")?;
        let (key, unit) = match (op.v.get("xy"), op.v.get("xy_a")) {
            (Some(_), Some(_)) => return Err(op.err("units_mixed", "xy")),
            (Some(_), None) => ("xy", BOND_A),
            (None, Some(_)) => ("xy_a", 1.0),
            (None, None) => return Err(op.err("missing_field", "xy")),
        };
        let list = op.list(key, MAX_ATOMS)?;
        if atoms.is_empty() {
            return Err(op.err("missing_field", "atoms"));
        }
        if list.is_empty() {
            return Err(op.err("missing_field", key));
        }
        if atoms.len() != list.len() {
            return Err(op.err(
                "xy_length",
                &format!("{} atoms, {} points", atoms.len(), list.len()),
            ));
        }
        let mut pts = Vec::with_capacity(list.len());
        for p in list {
            match p {
                Value::Arr(a) if a.len() == 2 => match (&a[0], &a[1]) {
                    (Value::Num(x), Value::Num(y)) if x.is_finite() && y.is_finite() => {
                        pts.push([r4(x * unit), r4(y * unit)])
                    }
                    (Value::Num(_), Value::Num(_)) => return Err(op.err("xy_not_finite", key)),
                    _ => return Err(op.err("bad_field", key)),
                },
                _ => return Err(op.err("bad_field", key)),
            }
        }
        for &id in &atoms {
            self.slot(op, id)?;
        }
        for (&id, p) in atoms.iter().zip(pts) {
            self.slot(op, id)?.xy = Some(p);
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "edit_xy_tests.rs"]
mod tests;
