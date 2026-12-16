//! Condensed Fukui indices against native xTB 6.7.1 (GFN2, `--acc 0.01 --norestart --sp`, charges 0/+1/-1, `--uhf` 0/1/1, gas phase) on four
//! synthetic geometries. The charges are the eight-decimal `charges` files of the three single points; the printed indices are the three-decimal
//! `--vfukui` table of the same geometry. Geometries are idealised, invented coordinates (no instrument data).

use super::fukui::{condensed, Atom, State};

struct Case {
    name: &'static str,
    z: &'static [u8],
    xyz: &'static [[f64; 3]],
    energy: [f64; 3],
    charges: [&'static [f64]; 3],
    printed: &'static [[f64; 3]],
}

const CASES: &[Case] = &[
    Case {
        name: "water",
        z: &[8, 1, 1],
        xyz: &[
            [0.000000, 0.000000, 0.119262],
            [0.000000, 0.763239, -0.477047],
            [0.000000, -0.763239, -0.477047],
        ],
        energy: [-5.070222286727, -4.398219157418, -4.832541734170],
        charges: [
            &[-0.56105341, 0.28052671, 0.28052671],
            &[0.03275589, 0.48362205, 0.48362205],
            &[-0.79480493, -0.10259754, -0.10259754],
        ],
        printed: &[
            [0.234, 0.594, 0.414],
            [0.383, 0.203, 0.293],
            [0.383, 0.203, 0.293],
        ],
    },
    Case {
        name: "ammonia",
        z: &[7, 1, 1, 1],
        xyz: &[
            [0.000000, 0.000000, 0.116489],
            [0.000000, 0.939731, -0.271808],
            [0.813831, -0.469865, -0.271808],
            [-0.813831, -0.469865, -0.271808],
        ],
        energy: [-4.426121326479, -3.820198094982, -4.213579412813],
        charges: [
            &[-0.42642795, 0.14214261, 0.14214267, 0.14214267],
            &[-0.00305707, 0.33435235, 0.33435236, 0.33435236],
            &[-0.63249079, -0.12250316, -0.12250303, -0.12250303],
        ],
        printed: &[
            [0.206, 0.423, 0.315],
            [0.265, 0.192, 0.228],
            [0.265, 0.192, 0.228],
            [0.265, 0.192, 0.228],
        ],
    },
    Case {
        name: "formaldehyde",
        z: &[6, 8, 1, 1],
        xyz: &[
            [0.000000, 0.000000, -0.529000],
            [0.000000, 0.000000, 0.676000],
            [0.000000, 0.935000, -1.108000],
            [0.000000, -0.935000, -1.108000],
        ],
        energy: [-7.175340101967, -6.589242429495, -7.285758748155],
        charges: [
            &[0.17822151, -0.27442803, 0.04810326, 0.04810326],
            &[0.19418985, 0.14393938, 0.33093539, 0.33093539],
            &[0.04361393, -0.67287623, -0.18536885, -0.18536885],
        ],
        printed: &[
            [0.135, 0.016, 0.075],
            [0.398, 0.418, 0.408],
            [0.233, 0.283, 0.258],
            [0.233, 0.283, 0.258],
        ],
    },
    Case {
        name: "methane",
        z: &[6, 1, 1, 1, 1],
        xyz: &[
            [0.000000, 0.000000, 0.000000],
            [0.629118, 0.629118, 0.629118],
            [-0.629118, -0.629118, 0.629118],
            [-0.629118, 0.629118, -0.629118],
            [0.629118, -0.629118, -0.629118],
        ],
        energy: [-4.175074573917, -3.553483983962, -3.891580569945],
        charges: [
            &[-0.15288099, 0.03822025, 0.03822025, 0.03822025, 0.03822025],
            &[-0.13235610, 0.28308902, 0.28308902, 0.28308902, 0.28308902],
            &[
                -0.15882380,
                -0.21029405,
                -0.21029405,
                -0.21029405,
                -0.21029405,
            ],
        ],
        printed: &[
            [0.006, 0.021, 0.013],
            [0.249, 0.245, 0.247],
            [0.249, 0.245, 0.247],
            [0.249, 0.245, 0.247],
            [0.249, 0.245, 0.247],
        ],
    },
];

#[test]
fn matches_native_xtb_vertical_fukui_on_four_geometries() {
    for case in CASES {
        // The `charges` files have eight decimals, so a sum can miss its total by 1e-8 and fail the kernel's balance check:
        // share the residual over the atoms (at most a few 1e-9 each, far below the three printed decimals).
        let totals = [0.0, 1.0, -1.0];
        let balanced: Vec<Vec<f64>> = case
            .charges
            .iter()
            .zip(totals)
            .map(|(q, t)| {
                let shift = (q.iter().sum::<f64>() - t) / q.len() as f64;
                q.iter().map(|x| x - shift).collect()
            })
            .collect();
        let atoms: Vec<Atom> = case
            .z
            .iter()
            .zip(case.xyz)
            .enumerate()
            .map(|(i, (&z, &xyz))| Atom {
                id: i as u32 + 1,
                atomic_number: z,
                xyz_angstrom: xyz,
            })
            .collect();
        let state = |k: usize, charge: i8, unpaired: u8| State {
            atoms: &atoms,
            method: "xtb 6.7.1 GFN2 acc 0.01 Mulliken-type charges",
            environment: "gas",
            charge,
            unpaired,
            converged: true,
            hartree: case.energy[k],
            charges: &balanced[k],
        };
        let rows = condensed([state(0, 0, 0), state(1, 1, 1), state(2, -1, 1)])
            .unwrap_or_else(|e| panic!("{}: {e:?}", case.name));
        for (row, printed) in rows.iter().zip(case.printed) {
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
