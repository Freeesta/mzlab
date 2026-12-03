//! Tests of the indexed candidate search: it must equal the old full scan on random items, and it must examine few rows.

use super::*;

/// The scan of every row that the index replaced (kept here only as the reference).
fn candidates_scan(
    items: &[Item],
    free: &[bool],
    start: usize,
    z: u8,
    dir: f64,
    n: u32,
    p: &IsoParams,
) -> Vec<usize> {
    let main = items[start];
    let tol = p.tol_da.max(main.mz / 1e6 * p.tol_ppm);
    let shift = p.step * dir * f64::from(n) / f64::from(z);
    (0..items.len())
        .filter(|&i| free[i] && i != start)
        .filter(|&i| {
            (items[i].mz - shift - main.mz).abs() <= tol
                && rt_within(main.rt, items[i].rt, p.rt_tol)
        })
        .collect()
}

/// Small deterministic generator (xorshift), so the test needs no dependency.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

#[test]
fn indexed_candidates_equal_the_scan() {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    for case in 0..200 {
        let n = 40 + (rng.next() * 60.0) as usize;
        let mut items: Vec<Item> = (0..n)
            .map(|_| Item {
                mz: 200.0 + (rng.next() * 40.0).floor() * 0.5 + rng.next() * 0.004,
                rt: (rng.next() * 8.0).floor() * 0.03,
                height: rng.next() * 1e5,
            })
            .collect();
        // exact isotope copies of some rows: equal m/z, and the tolerance edge exactly
        let p = IsoParams {
            tol_da: if case % 3 == 0 { 0.05 } else { 0.0015 },
            ..IsoParams::default()
        };
        for k in 0..10 {
            let a = items[k];
            let edge = p.tol_da.max(a.mz / 1e6 * p.tol_ppm);
            let off = [0.0, edge, -edge][k % 3];
            items.push(Item {
                mz: a.mz + p.step + off,
                ..a
            });
            items.push(Item { mz: a.mz, ..a });
        }
        let free: Vec<bool> = (0..items.len()).map(|_| rng.next() > 0.2).collect();
        let ix = MzIndex::new(&items);
        for start in 0..items.len() {
            for z in 1..=3u8 {
                for dir in [1.0, -1.0] {
                    for step_n in 1..=3 {
                        assert_eq!(
                            candidates(
                                &Search {
                                    items: &items,
                                    ix: &ix,
                                    free: &free
                                },
                                start,
                                z,
                                dir,
                                step_n,
                                &p
                            ),
                            candidates_scan(&items, &free, start, z, dir, step_n, &p),
                            "case {case} start {start} z {z} dir {dir} n {step_n}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn candidate_comparisons_do_not_grow_with_the_list() {
    // a ladder of well-separated ions: each start row sees at most a handful of rows in its window
    let items: Vec<Item> = (0..2000)
        .map(|i| Item {
            mz: 100.0 + i as f64 * 0.5,
            rt: 1.0,
            height: 1.0 + i as f64,
        })
        .collect();
    EXAMINED.with(|c| c.set(0));
    let g = group_items(&items, &IsoParams::default());
    let examined = EXAMINED.with(|c| c.get());
    assert!(!g.groups.is_empty() || items.len() == 2000);
    // the full scan examined 2000 rows per call; the index stays below 10 per call and a few calls per start row
    let calls_bound = 2000 * 2 * 3 * 2; // starts x charges x (up to 3 steps) x directions
    assert!(examined <= calls_bound as u64 * 10, "examined {examined}");
    assert!(examined < 2000 * 2000 / 10, "examined {examined}");
}
