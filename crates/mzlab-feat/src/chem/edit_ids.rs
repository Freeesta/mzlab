//! The targets of `atom.set` and `bond.set`: one atom `id` or a list `ids`, one bond `a`,`b` or a list `bonds` of `[a,b]` pairs, never both.
//! A list applies to every target with the same fields; the first target that does not exist fails the operation with the error of the
//! single form. The exact inverse of a list is one single operation per target.

use mzlab_core::error::Result;

use super::edit::Ed;

use super::edit_op::Op;
use super::edit_set::MAX_BONDS;

impl Op<'_> {
    /// The atoms `id` or `ids` names (at least one).
    pub(super) fn atom_targets(&self) -> Result<Vec<u32>> {
        match (self.v.get("id"), self.v.get("ids")) {
            (Some(_), Some(_)) => Err(self.err("bad_field", "id and ids")),
            (None, Some(_)) => match self.ids("ids")? {
                v if v.is_empty() => Err(self.err("missing_field", "ids")),
                v => Ok(v),
            },
            _ => Ok(vec![self.id("id")?]),
        }
    }

    /// The bonds `a`,`b` or `bonds` names, as atom pairs (at least one).
    pub(super) fn bond_targets(&self) -> Result<Vec<(u32, u32)>> {
        let both = self.v.get("a").or(self.v.get("b")).is_some();
        match (both, self.v.get("bonds")) {
            (true, Some(_)) => Err(self.err("bad_field", "a, b and bonds")),
            (false, Some(_)) => {
                let list = self.list("bonds", MAX_BONDS)?;
                if list.is_empty() {
                    return Err(self.err("missing_field", "bonds"));
                }
                list.iter()
                    .map(|p| match (p.at(0), p.arr().len()) {
                        (Some(a), 2) => {
                            Ok((self.id_in(a, "bonds")?, self.id_in(&p.arr()[1], "bonds")?))
                        }
                        _ => Err(self.err("bad_field", "bonds")),
                    })
                    .collect()
            }
            _ => Ok(vec![(self.id("a")?, self.id("b")?)]),
        }
    }
}

impl Ed {
    #[inline(never)]
    pub(super) fn atom_set(&mut self, op: &Op) -> Result<()> {
        op.only(&["id", "ids", "el", "chg", "iso", "rad", "h", "label"])?;
        let ids = op.atom_targets()?;
        for &id in &ids {
            self.slot(op, id)?;
        }
        if ["el", "chg", "iso", "rad", "h", "label"]
            .iter()
            .all(|k| op.v.get(k).is_none())
        {
            return Err(op.err("missing_field", "el, chg, iso, rad, h or label"));
        }
        ids.iter().try_for_each(|&id| self.atom_fields(op, id))
    }

    #[inline(never)]
    pub(super) fn bond_set(&mut self, op: &Op) -> Result<()> {
        op.only(&["a", "b", "bonds", "o", "wedge"])?;
        let pairs = op.bond_targets()?;
        let at = pairs
            .iter()
            .map(|&(a, b)| self.bond_at(op, a, b))
            .collect::<Result<Vec<_>>>()?;
        let (o, w) = (op.int("o", 1, 3)?, op.wedge()?);
        if o.is_none() && w.is_none() {
            return Err(op.err("missing_field", "o or wedge"));
        }
        for (&(a, b), k) in pairs.iter().zip(at) {
            if let Some(o) = o.filter(|&o| self.bonds[k].2 != o as u8) {
                self.bonds[k].2 = o as u8;
                self.sets.shape.add(a);
                self.sets.shape.add(b);
            }
            self.mark(op, a, b, w);
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "edit_ids_tests.rs"]
mod tests;
