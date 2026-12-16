//! Condensed Fukui indices against native xTB 6.7.1 (GFN2, `--acc 0.01 --norestart --sp`, charges 0/+1/-1, `--uhf` 0/1/1, gas phase) on four
//! synthetic geometries. The charges are the eight-decimal `charges` files of the three single points; the printed indices are the three-decimal
//! `--vfukui` table of the same geometry. Geometries are idealised, invented coordinates (no instrument data). Data: `tests/data/fukui_xtb.txt`.

use super::fukui::{condensed, Atom, State};

const DATA: &str = include_str!("../../tests/data/fukui_xtb.txt");

#[derive(Default)]
struct Case {
    name: String,
    atoms: Vec<Atom>,
    energy: Vec<f64>,
    charges: Vec<Vec<f64>>,
    printed: Vec<Vec<f64>>,
}

fn numbers(words: &[&str]) -> Vec<f64> {
    words.iter().map(|w| w.parse().unwrap()).collect()
}

fn cases() -> Vec<Case> {
    let mut all: Vec<Case> = Vec::new();
    for line in DATA.lines().filter(|l| !l.starts_with('#')) {
        let w: Vec<&str> = line.split_whitespace().collect();
        if w.len() < 2 {
            continue;
        }
        if w[0] == "case" {
            all.push(Case {
                name: w[1].into(),
                ..Case::default()
            });
            continue;
        }
        let case = all.last_mut().unwrap();
        let v = numbers(&w[1..]);
        match w[0] {
            "atom" => case.atoms.push(Atom {
                id: case.atoms.len() as u32 + 1,
                atomic_number: v[0] as u8,
                xyz_angstrom: [v[1], v[2], v[3]],
            }),
            "energy" => case.energy = v,
            "charges" => case.charges.push(v),
            _ => case.printed.push(v),
        }
    }
    all
}

/// The `charges` files have eight decimals, so a sum can miss its total by 1e-8 and fail the kernel's balance check:
/// share the residual over the atoms (a few 1e-9 each, far below the three printed decimals).
fn balanced(q: &[f64], total: f64) -> Vec<f64> {
    let shift = (q.iter().sum::<f64>() - total) / q.len() as f64;
    q.iter().map(|x| x - shift).collect()
}

#[test]
fn matches_native_xtb_vertical_fukui_on_four_geometries() {
    for case in cases() {
        let q: Vec<Vec<f64>> = case
            .charges
            .iter()
            .zip([0.0, 1.0, -1.0])
            .map(|(q, t)| balanced(q, t))
            .collect();
        let state = |k: usize, charge: i8, unpaired: u8| State {
            atoms: &case.atoms,
            method: "xtb 6.7.1 GFN2 acc 0.01",
            environment: "gas",
            charge,
            unpaired,
            converged: true,
            hartree: case.energy[k],
            charges: &q[k],
        };
        let rows = condensed([state(0, 0, 0), state(1, 1, 1), state(2, -1, 1)])
            .unwrap_or_else(|e| panic!("{}: {e:?}", case.name));
        assert_eq!(rows.len(), case.printed.len(), "{}", case.name);
        for (row, printed) in rows.iter().zip(&case.printed) {
            for (v, p) in row.iter().zip(printed) {
                assert!(
                    (v - p).abs() < 1.5e-3,
                    "{}: {v} against printed {p}",
                    case.name
                );
            }
        }
    }
}
