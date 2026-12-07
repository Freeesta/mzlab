//! Q1 of each SRM event from the v66 method/transition table in the pre-data window, in one pass over the bytes.
//! Used by `RawFileReader::open_with`; equivalent to scanning the window once per event.
use std::collections::HashMap;

use crate::bytes::read_f64_le;
use crate::error::Result;

/// The upper edges two values of which count as the same window.
fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.002
}

/// The precursors of the table, in table order, each with the upper edges of its rows.
type Table = Vec<(f64, Vec<f64>)>;

/// Q1 of each event of `targets` (`event -> upper edge of its highest product window`). The table holds one `[q1][lo][hi]` row per product window: a row
/// is a byte position `i` (from 16) where the f64 at `i` is within 0.002 of an edge looked for, the f64 at `i - 8` is below it by less than 0.1, and the
/// f64 at `i - 16` is in (50, 3000). An event with its `windows` takes the precursor whose rows hold the most of them (`pick`): two precursors that share
/// their highest product no longer take the Q1 of the first. An event without windows takes the first row of its edge. Events without a match are left out.
pub(crate) fn v66_q1_by_event(
    data: &[u8],
    targets: &HashMap<u16, f64>,
    windows: &HashMap<u16, Vec<(f32, f32)>>,
) -> Result<HashMap<u16, f64>> {
    let mut events: Vec<u16> = targets.keys().copied().collect();
    events.sort_unstable();
    // the edges each event looks for, in event order
    let mut wanted: Vec<(u16, Vec<f64>)> = Vec::new();
    let (mut first, mut last) = (f64::INFINITY, f64::NEG_INFINITY);
    for &e in &events {
        let mut w = Vec::new();
        match windows.get(&e) {
            Some(x) => w.extend(x.iter().map(|x| f64::from(x.1))),
            None => w.extend(targets.get(&e)),
        }
        for &t in &w {
            first = first.min(t);
            last = last.max(t);
        }
        wanted.push((e, w));
    }
    // the rows in file order, and the precursors with the edges of their rows
    let mut rows: Vec<(f64, f64)> = Vec::new();
    let mut table: Table = Vec::new();
    for i in 16..data.len().saturating_sub(8) {
        let hi = read_f64_le(data, i)?;
        if !(hi >= first - 0.01 && hi <= last + 0.01) {
            continue;
        }
        let lo = read_f64_le(data, i - 8)?;
        let q1 = read_f64_le(data, i - 16)?;
        if !(hi > lo && (hi - lo) < 0.1 && q1 > 50.0 && q1 < 3000.0) {
            continue;
        }
        if !wanted.iter().any(|w| w.1.iter().any(|&t| near(hi, t))) {
            continue;
        }
        rows.push((q1, hi));
        match table.iter_mut().find(|r| r.0 == q1) {
            Some(r) => r.1.push(hi),
            None => table.push((q1, vec![hi])),
        }
    }
    let mut out = HashMap::new();
    for (k, (event, want)) in wanted.iter().enumerate() {
        let q1 = if windows.contains_key(event) {
            // the events before this one with the same windows have taken the precursors before
            let same = |w: &&(u16, Vec<f64>)| {
                w.1.len() == want.len() && w.1.iter().zip(want).all(|(a, b)| near(*a, *b))
            };
            pick(&table, want, wanted[..k].iter().filter(same).count())
        } else {
            rows.iter().find(|r| near(r.1, want[0])).map(|r| r.0)
        };
        if let Some(q1) = q1 {
            out.insert(*event, q1);
        }
    }
    Ok(out)
}

/// The precursor of an event that looks for the edges `want`, the `twin`-th event with those edges: among the precursors whose rows hold the most of
/// them (a table can lack one), first those that hold nothing else, each counted once per time it holds them; past the end, the last one.
fn pick(table: &Table, want: &[f64], twin: usize) -> Option<f64> {
    // of a precursor: how many edges its rows hold, the fewest times it holds one, whether it holds nothing else
    let stat = |his: &[f64]| -> (usize, usize, bool) {
        let (mut held, mut least) = (0, usize::MAX);
        for t in want {
            let n = his.iter().filter(|h| near(**h, *t)).count();
            if n > 0 {
                held += 1;
                least = least.min(n);
            }
        }
        let only = his.iter().all(|h| want.iter().any(|t| near(*h, *t)));
        (held, least, only)
    };
    let mut most = 0;
    for r in table {
        most = most.max(stat(&r.1).0);
    }
    let mut q1 = None;
    for only in [true, false] {
        let mut left = twin;
        for r in table {
            let (held, least, alone) = stat(&r.1);
            if most == 0 || held != most || (only && !alone) {
                continue;
            }
            q1 = Some(r.0);
            if left < least {
                break;
            }
            left -= least;
        }
        if q1.is_some() {
            break;
        }
    }
    q1
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The per-event scan this pass replaced, kept as the reference.
    fn slow(data: &[u8], targets: &HashMap<u16, f64>) -> HashMap<u16, f64> {
        let mut m = HashMap::new();
        'outer: for (&event, &t) in targets {
            for i in 16..data.len().saturating_sub(8) {
                let hi = read_f64_le(data, i).unwrap();
                if (hi - t).abs() < 0.002 {
                    let lo = read_f64_le(data, i - 8).unwrap();
                    if hi > lo && (hi - lo) < 0.1 {
                        let q1 = read_f64_le(data, i - 16).unwrap();
                        if q1 > 50.0 && q1 < 3000.0 {
                            m.insert(event, q1);
                            continue 'outer;
                        }
                    }
                }
            }
        }
        m
    }

    #[test]
    fn one_pass_matches_per_event_scan() {
        let mut state = 0x2545_f491_4f6c_dd1du64;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        for _ in 0..200 {
            let mut data: Vec<u8> = (0..(next() % 400)).map(|_| next() as u8).collect();
            let mut targets = HashMap::new();
            for e in 0..(1 + next() % 5) as u16 {
                let t = 100.0 + (next() % 50) as f64 * 0.001 + (next() % 3) as f64 * 100.0;
                targets.insert(e, t);
                // Plant [q1][lo][hi] at a random (often unaligned) offset, sometimes twice and sometimes shifted by 0.0015.
                for _ in 0..(next() % 3) {
                    let hi = t + (next() % 3) as f64 * 0.0015 - 0.0015;
                    let mut rec = Vec::new();
                    rec.extend((50.0 + (next() % 100) as f64).to_le_bytes());
                    rec.extend((hi - 0.02).to_le_bytes());
                    rec.extend(hi.to_le_bytes());
                    let at = (next() as usize) % (data.len() + 1);
                    data.splice(at..at, rec);
                }
            }
            assert_eq!(
                v66_q1_by_event(&data, &targets, &HashMap::new()).unwrap(),
                slow(&data, &targets)
            );
        }
    }

    fn table(rows: &[(f64, f64)]) -> Vec<u8> {
        let mut data = vec![0u8; 16];
        for &(q1, centre) in rows {
            for v in [q1, centre - 0.001, centre + 0.001] {
                data.extend(v.to_le_bytes());
            }
        }
        data.extend([0u8; 8]);
        data
    }

    fn windows(centres: &[f64]) -> Vec<(f32, f32)> {
        centres
            .iter()
            .map(|c| ((c - 0.001) as f32, (c + 0.001) as f32))
            .collect()
    }

    /// Four precursors that share their highest product; two of them have the same products, and one of those is monitored by two events.
    #[test]
    fn precursors_that_share_their_highest_product_keep_their_own_q1() {
        let data = table(&[
            (210.011, 61.08),
            (210.011, 150.05),
            (210.024, 61.05),
            (210.024, 150.05),
            (210.061, 61.08),
            (210.061, 150.05),
            (210.103, 88.05),
            (210.103, 95.12),
            (210.103, 150.05),
            (210.061, 61.08),
            (210.061, 150.05),
        ]);
        let events = [
            (1u16, vec![61.05, 150.05]),
            (2, vec![61.08, 150.05]),
            (3, vec![88.05, 95.12, 150.05]),
            (4, vec![61.08, 150.05]),
            (5, vec![61.08, 150.05]),
        ];
        let targets: HashMap<u16, f64> = events.iter().map(|(e, _)| (*e, 150.051)).collect();
        let w: HashMap<u16, Vec<(f32, f32)>> =
            events.iter().map(|(e, c)| (*e, windows(c))).collect();
        let got = v66_q1_by_event(&data, &targets, &w).unwrap();
        let q1: Vec<f64> = (1..=5).map(|e| got[&e]).collect();
        assert_eq!(q1, [210.024, 210.011, 210.103, 210.061, 210.061]);
        // without the windows every event takes the first precursor of the shared edge, as before
        let old = v66_q1_by_event(&data, &targets, &HashMap::new()).unwrap();
        assert!((1..=5).all(|e| old[&e] == 210.011));
    }

    /// The table lacks the row of one product of an event: the event still takes the precursor that holds its other product and nothing else.
    #[test]
    fn an_event_with_a_product_the_table_lacks_takes_the_precursor_of_the_others() {
        let data = table(&[(330.02, 81.03), (330.02, 170.06), (328.07, 81.03)]);
        let events = [(1u16, vec![72.01, 81.03]), (2, vec![81.03, 170.06])];
        let targets: HashMap<u16, f64> = [(1, 81.031), (2, 170.061)].into_iter().collect();
        let w: HashMap<u16, Vec<(f32, f32)>> =
            events.iter().map(|(e, c)| (*e, windows(c))).collect();
        let got = v66_q1_by_event(&data, &targets, &w).unwrap();
        assert_eq!((got[&1], got[&2]), (328.07, 330.02));
    }
}
