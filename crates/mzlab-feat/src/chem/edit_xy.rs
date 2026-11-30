//! `atoms.xy` of the edit patch: sets the 2D position of several atoms in one operation, in angstrom (the unit of the scene's `xy`, so the
//! exact inverse is the same operation carrying the positions the scene showed before; a bond-length unit would not round-trip).

use mzlab_core::error::Result;
use mzlab_core::json::Value;

use super::draw::MAX_ATOMS;
use super::edit::Ed;
use super::edit_op::{r4, Op};

impl Ed {
    /// `atoms` and `xy` (`[[x,y],...]`, angstrom) of the same length: each atom goes to its point, rounded to 4 decimals.
    #[inline(never)]
    pub(super) fn atoms_xy(&mut self, op: &Op) -> Result<()> {
        op.only(&["atoms", "xy"])?;
        let atoms = op.ids("atoms")?;
        let list = op.list("xy", MAX_ATOMS)?;
        if atoms.is_empty() {
            return Err(op.err("missing_field", "atoms"));
        }
        if list.is_empty() {
            return Err(op.err("missing_field", "xy"));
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
                        pts.push([r4(*x), r4(*y)])
                    }
                    (Value::Num(_), Value::Num(_)) => return Err(op.err("xy_not_finite", "xy")),
                    _ => return Err(op.err("bad_field", "xy")),
                },
                _ => return Err(op.err("bad_field", "xy")),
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
