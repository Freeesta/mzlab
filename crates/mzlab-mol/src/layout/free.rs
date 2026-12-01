//! Where a new atom goes when it is bonded to a placed atom and no position is given (`sprout` of the edit patch). One rule: the new atom
//! sits one ideal bond length (1.5 angstrom) from the atom, in the direction below, decided from the placed neighbours of the atom only.
//!   - no placed neighbour: east (+x);
//!   - one: 120 degrees counter-clockwise from that neighbour (the chain zigzag);
//!   - two or more: the middle of the largest empty angle (the first one, counter-clockwise from the lowest angle, on a tie).

use super::place::largest_gap;
use super::trig::{add, angle, scale, sub, unit, PI, V};
use super::BOND_A;

/// Position of a new atom bonded to the atom at `from`, given the positions of the neighbours already placed around it.
pub fn free_xy(from: V, placed: &[V]) -> V {
    let angles: Vec<f64> = placed.iter().map(|&q| angle(sub(q, from))).collect();
    let dir = match angles.len() {
        0 => 0.0,
        1 => angles[0] + 2.0 * PI / 3.0,
        _ => {
            let (start, size) = largest_gap(&angles);
            start + size / 2.0
        }
    };
    add(from, scale(unit(dir), BOND_A))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: V, b: V) -> bool {
        (a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9
    }

    #[test]
    fn no_neighbour_goes_east() {
        assert!(close(free_xy([1.0, 2.0], &[]), [2.5, 2.0]));
    }

    #[test]
    fn one_neighbour_makes_120_degrees() {
        let p = free_xy([0.0, 0.0], &[[-1.5, 0.0]]);
        let a = angle(p);
        assert!((a - (PI + 2.0 * PI / 3.0 - 2.0 * PI)).abs() < 1e-9);
        assert!(((p[0] * p[0] + p[1] * p[1]).sqrt() - BOND_A).abs() < 1e-9);
    }

    #[test]
    fn two_neighbours_take_the_largest_gap() {
        // neighbours at 0 and 120 degrees: the free direction is 240 degrees
        let n = [unit(0.0), unit(2.0 * PI / 3.0)].map(|u| scale(u, 1.5));
        let p = free_xy([0.0, 0.0], &n);
        assert!(close(p, scale(unit(4.0 * PI / 3.0), 1.5)));
    }

    #[test]
    fn three_neighbours_bisect_the_widest() {
        let n = [0.0, 1.0, 3.0].map(|a| scale(unit(a), 1.5));
        let p = free_xy([0.0, 0.0], &n);
        let d = angle(p);
        // the widest gap is from 3 rad to 2 pi (3.28 rad): its middle is 3 + 1.64 = 4.64 rad, that is -1.64
        assert!((d - (3.0 + (2.0 * PI - 3.0) / 2.0 - 2.0 * PI)).abs() < 1e-9);
    }
}
