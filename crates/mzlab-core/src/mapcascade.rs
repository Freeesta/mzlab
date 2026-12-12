//! The channel choice of the chromatogram cascade of the RT x m/z map (`api/mapcascade`, `docs/agenti/data-map.md`): from the grid of a map (row =
//! RT, column = m/z cell) the columns with real signal, the highest first. Pure: the route in `maproute.rs` builds the grid and writes the answer.

/// One chosen column: its index, the height of its highest row and that row.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pick {
    pub col: usize,
    pub height: f32,
    pub row: usize,
}

/// For each column its highest value and the first row that holds it.
fn column_tops(m: &[f32], nrt: usize, nmz: usize) -> Vec<(f32, usize)> {
    let mut top = vec![(0.0f32, 0usize); nmz];
    for i in 0..nrt {
        for (j, t) in top.iter_mut().enumerate() {
            let v = m[i * nmz + j];
            if v > t.0 {
                *t = (v, i);
            }
        }
    }
    top
}

/// The top `n` columns of the `nrt x nmz` row-major grid `m` by their highest value (the grid is background-free when the caller asked for it): a column
/// must be a local maximum of the column heights (a peak spread over neighbour cells is one channel), at least `sep` cells away from a higher pick,
/// and above zero. Ties go to the lower column. The result is sorted by column (m/z ascending).
pub fn pick(m: &[f32], nrt: usize, nmz: usize, n: usize, sep: usize) -> Vec<Pick> {
    if nrt == 0 || nmz == 0 || m.len() < nrt * nmz {
        return Vec::new();
    }
    let top = column_tops(m, nrt, nmz);
    let h = |j: usize| top[j].0;
    let mut cand: Vec<usize> = (0..nmz)
        .filter(|&j| {
            h(j) > 0.0 && (j == 0 || h(j) > h(j - 1)) && (j + 1 == nmz || h(j) >= h(j + 1))
        })
        .collect();
    crate::sortc::slice_by(&mut cand, |&a, &b| h(b).total_cmp(&h(a)).then(a.cmp(&b)));
    let mut out: Vec<Pick> = Vec::new();
    for j in cand {
        if out.len() == n {
            break;
        }
        if out.iter().all(|p| p.col.abs_diff(j) > sep) {
            out.push(Pick {
                col: j,
                height: top[j].0,
                row: top[j].1,
            });
        }
    }
    crate::sortc::slice_by_key(&mut out, |p| p.col);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(cols: &[(usize, f32)], nrt: usize, nmz: usize) -> Vec<f32> {
        let mut m = vec![0.0; nrt * nmz];
        for &(j, v) in cols {
            m[(nrt / 2) * nmz + j] = v;
        }
        m
    }

    #[test]
    fn takes_the_highest_columns_in_mz_order() {
        let m = grid(&[(2, 5.0), (5, 9.0), (8, 7.0), (11, 1.0)], 6, 14);
        let p = pick(&m, 6, 14, 3, 0);
        assert_eq!(p.iter().map(|p| p.col).collect::<Vec<_>>(), vec![2, 5, 8]);
        assert_eq!(p[1].row, 3);
    }

    #[test]
    fn a_spread_peak_is_one_channel_and_empty_columns_are_never_picked() {
        let m = grid(&[(4, 3.0), (5, 9.0), (6, 4.0)], 4, 10);
        assert_eq!(pick(&m, 4, 10, 15, 0).len(), 1);
        let m = grid(&[(3, 5.0), (7, 4.0)], 4, 10);
        assert_eq!(
            pick(&m, 4, 10, 15, 3)
                .iter()
                .map(|p| p.col)
                .collect::<Vec<_>>(),
            vec![3, 7]
        );
        assert!(pick(&[0.0; 40], 4, 10, 5, 0).is_empty());
    }

    #[test]
    fn the_separation_drops_the_lower_of_two_close_peaks() {
        let m = grid(&[(3, 5.0), (5, 4.0), (9, 2.0)], 4, 12);
        assert_eq!(
            pick(&m, 4, 12, 15, 2)
                .iter()
                .map(|p| p.col)
                .collect::<Vec<_>>(),
            vec![3, 9]
        );
    }
}
