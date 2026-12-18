//! TOF `.wiff` blocks against the mzML that ProteoWizard wrote for the same public runs (TripleTOF 5600 SWATH, ZenoTOF 7600 TOF-MS): the decoded
//! bins, the bin step of the method and the per-scan calibration give the same points, counts and m/z as msconvert. Skipped without the data repository.

#![allow(clippy::disallowed_methods)]

use std::path::PathBuf;

use mzlab_core::wiff::dad::{decode_tof_block, tof_bin_step, TofSampleData};
use mzlab_core::wiff::{container, idx, scan};

#[path = "../../../tools/dati_percorsi.rs"]
mod dati_percorsi;

/// The first scans of each run are compared; the 5600 run has MS1 (4 ticks) and MS2 (8 ticks) experiments, the Zeno run one experiment of 80 ticks.
const RUNS: [(&str, &str, &str); 2] = [
    (
        "tripletof5600_swath37_PXD014141",
        "IV_CG_170208_FAZ_4",
        "TripleTOF 5600",
    ),
    (
        "zenotof7600_tofms_PXD054948",
        "20230110_Enbrel-desialylated_25ng",
        "ZenoTOF 7600",
    ),
];

fn pair(dir: &str, stem: &str) -> Option<(PathBuf, PathBuf)> {
    let wiff = dati_percorsi::path(&format!("dati/formati/sciex/wiff/{dir}/{stem}.wiff"))?;
    let mzml = dati_percorsi::path(&format!(
        "dati/riferimenti_msconvert/formati/sciex/wiff/{dir}/{stem}.mzML"
    ))?;
    Some((wiff, mzml))
}

#[test]
fn tdc_blocks_give_the_points_and_mz_of_msconvert() {
    let mut compared = 0usize;
    for (dir, stem, label) in RUNS {
        let Some((wiff_path, mzml_path)) = pair(dir, stem) else {
            eprintln!("SKIP wiff_tof_reference {label}: no data repository (MZLAB_DATI)");
            continue;
        };
        let name = wiff_path.file_name().unwrap().to_string_lossy().to_string();
        let ole = container(std::fs::read(&wiff_path).unwrap(), &name).unwrap();
        let scan_bytes = std::fs::read(wiff_path.with_extension("wiff.scan")).unwrap();
        let tof = TofSampleData::read(&ole, 1).expect("TOF calibration");
        let table = ole.read("SampleSubtree/SampleIdxTable").unwrap();
        let section = idx::sections(&table)
            .into_iter()
            .find(|x| x.0 == 1)
            .and_then(|x| x.1)
            .unwrap_or(20);
        let rows = ole.read("SampleSubtree/Sample1/Idx").unwrap();
        let n_scans = (rows.len() - 32) / 54;
        // the experiments of a cycle: the ids of the mzML name them, the index lists every experiment of every cycle in turn
        let n_exp = (0..)
            .take_while(|&e| tof_bin_step(&ole, 1, e).is_some())
            .count();
        assert!(n_exp > 0, "{label}: no experiment with a bin step");
        let want = mzlab_core::mzml::read(std::io::BufReader::new(
            std::fs::File::open(&mzml_path).unwrap(),
        ))
        .unwrap();
        let non_empty: Vec<usize> = (0..n_scans)
            .filter(|&i| {
                u32::from_le_bytes(rows[32 + 54 * i + 4..32 + 54 * i + 8].try_into().unwrap()) > 0
            })
            .collect();
        for (k, sp) in want.spectra.iter().take(40).enumerate() {
            let i = non_empty[k];
            let rec = &rows[32 + 54 * i..32 + 54 * (i + 1)];
            let off = u32::from_le_bytes(rec[0..4].try_into().unwrap()) as usize;
            let sz = u32::from_le_bytes(rec[4..8].try_into().unwrap()) as usize;
            let at = section as usize + off + scan::PAYLOAD_SKIP as usize;
            let step = tof_bin_step(&ole, 1, i % n_exp).expect("bin step");
            let pts = decode_tof_block(&scan_bytes[at..at + sz], step).unwrap();
            // msconvert writes a zero-count neighbour next to some points: only the non-zero ones are compared
            let got: Vec<(f64, f64)> = pts
                .iter()
                .map(|&(b, c)| (tof.bin_to_mz(i, b), f64::from(c)))
                .collect();
            let exp: Vec<(f64, f64)> = (0..sp.mz.len())
                .map(|j| (sp.mz[j], sp.intensity_f64(j)))
                .filter(|&(_, y)| y > 0.0)
                .collect();
            assert_eq!(got.len(), exp.len(), "{label} scan {i}: number of points");
            for (g, e) in got.iter().zip(&exp) {
                assert_eq!(g.1, e.1, "{label} scan {i}: count");
                assert!(
                    (g.0 - e.0).abs() <= 1e-9 * e.0.max(1.0),
                    "{label} scan {i}: m/z {} against {}",
                    g.0,
                    e.0
                );
            }
            compared += 1;
        }
    }
    eprintln!("{compared} scans compared with msconvert");
}
