//! `sprout` of the edit patch: a new atom bonded to an existing one in one operation. The new atom gets the next free id (as `atom.add` without
//! `id`), so the exact inverse is `remove` of that id (its bond goes with it). With a position (`x`,`y` in bond lengths or `x_a`,`y_a` in
//! angstrom, never mixed) the atom is put there; without one it goes one bond length from the placed atom in its free direction (`mzlab_mol::free_xy`: the one rule, in
//! `layout/free.rs`); when the atom itself is not placed it is laid out at the end, as an `atom.add` without a position.

use mzlab_core::error::{Error, Result};
use mzlab_mol::Atom;

use super::draw::MAX_ATOMS;
use super::edit::Ed;
use super::edit_op::{r4, Op};
use super::edit_set::{Slot, MAX_BONDS};

impl Ed {
    #[inline(never)]
    pub(super) fn sprout(&mut self, op: &Op) -> Result<()> {
        op.only(&["atom", "el", "o", "x", "y", "x_a", "y_a"])?;
        let from = op.id("atom")?;
        self.slot(op, from)?;
        let el = op
            .text("el")?
            .ok_or_else(|| op.err("missing_field", "el"))?;
        Self::element(op, el)?;
        let o = op.int("o", 1, 3)?.unwrap_or(1) as u8;
        let xy = op
            .point(["x", "y", "x_a", "y_a"])?
            .or_else(|| self.free_spot(from));
        if self.slots.len() >= MAX_ATOMS {
            return Err(Error::new("err.mol.draw.tooBig").with("max", MAX_ATOMS));
        }
        if self.bonds.len() >= MAX_BONDS {
            return Err(op.err("too_many_bonds", "at most 2500 bonds"));
        }
        let id = self.next;
        self.slots.push(Slot {
            id,
            atom: Atom {
                el: el.to_string(),
                iso: 0,
                chg: 0,
                rad: 0,
                h: 0,
            },
            xy,
            label: None,
            stg: None,
            stg_op: None,
        });
        self.next = id + 1;
        self.added.push(id);
        self.bonds.push((from, id, o));
        self.sets.shape.add(from);
        self.sets.shape.add(id);
        // marks the new atom's hydrogens to be counted from its element and bond
        self.atom_fields(op, id)
    }

    /// The position of a new atom bonded to the placed atom `from`, from its placed neighbours; `None` when `from` is not placed.
    fn free_spot(&self, from: u32) -> Option<[f64; 2]> {
        let at = |id: u32| self.slots.iter().find(|s| s.id == id).and_then(|s| s.xy);
        let p = at(from)?;
        let near: Vec<[f64; 2]> = self
            .bonds
            .iter()
            .filter_map(|&(a, b, _)| match (a == from, b == from) {
                (true, false) => at(b),
                (false, true) => at(a),
                _ => None,
            })
            .collect();
        let q = mzlab_mol::free_xy(p, &near);
        Some([r4(q[0]), r4(q[1])])
    }
}

#[cfg(test)]
#[path = "edit_sprout_tests.rs"]
mod tests;
