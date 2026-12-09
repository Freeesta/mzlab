use super::super::lccal::{Calibration, Miss, MASS_CAL_HEAD};
use super::super::lcprofile::{lzf, run_length};

#[test]
fn run_length_skips_and_changes_width() {
    // header 4 bytes, −first = −2 (points 0 and 1 skipped), then width 4: 7; −(1<<2|1)−1: skip 1, width 2: 300
    let mut s = vec![0u8; 4];
    s.extend((-2i32).to_le_bytes());
    s.extend(7i32.to_le_bytes());
    s.extend((!(1i32 << 2 | 1)).to_le_bytes());
    s.extend(300i16.to_le_bytes());
    let y = run_length(&s, 6).unwrap();
    assert_eq!(y, vec![0, 0, 7, 0, 300, 0]);
}

#[test]
fn lzf_literal_and_back_reference() {
    // literal run of 3 bytes, then a back reference of length 4 at distance 3
    let s = [2u8, 1, 2, 3, 2 << 5, 2];
    assert_eq!(lzf(&s, 7).unwrap(), vec![1, 2, 3, 1, 2, 3, 1]);
    assert!(lzf(&s, 9).is_err());
}

#[test]
fn calibration_uses_the_scan_coefficients_and_never_others() {
    let xml = "<DefaultCalibration DefaultCalibrationID=\"1\"><Step Number=\"1\"><CalibrationFormula>Traditional</CalibrationFormula><ValueUseFlags>0</ValueUseFlags><Values><Value Number=\"1\">0.5</Value><Value Number=\"2\">2</Value></Values></Step><Step Number=\"2\"><CalibrationFormula>Polynomial</CalibrationFormula><ValueUseFlags>1</ValueUseFlags><Values><Value Number=\"1\">0</Value><Value Number=\"2\">100</Value><Value Number=\"3\">3</Value></Values></Step></DefaultCalibration>";
    // a scan without its own coefficients (MassCalOffset 0): the default, (0.5·(10−2))² − 3·10⁰ = 16 − 3
    let c = Calibration::parse(None, Some(xml.as_bytes()));
    assert_eq!(c.mz(Some(1), None, false, 10.0), Ok(13.0));
    assert_eq!(c.mz(None, None, false, 10.0), Ok(13.0));
    // one that has them and no MSMassCal.bin, or names a calibration that is not there: no m/z
    assert_eq!(c.mz(Some(1), Some(0), true, 10.0), Err(Miss::NoRecord));
    assert_eq!(c.mz(Some(2), None, false, 10.0), Err(Miss::NoDefault));
    let mut cal = vec![0u8; MASS_CAL_HEAD];
    cal.extend(10u32.to_le_bytes());
    for v in [1.0f64, 0.0, 0.0, 100.0, 1.0] {
        cal.extend(v.to_le_bytes());
    }
    cal.extend([0u8; 40]);
    // an emptied record (all zeros)
    cal.extend([0u8; 84]);
    let c = Calibration::parse(Some(&cal), Some(xml.as_bytes()));
    assert_eq!(c.mz(Some(1), Some(0), true, 10.0), Ok(99.0));
    assert_eq!(c.mz(Some(1), Some(1), true, 10.0), Err(Miss::NoRecord));
    assert_eq!(c.mz(Some(1), Some(5), true, 10.0), Err(Miss::NoRecord));
}

#[test]
fn a_profile_of_16_million_points_does_not_fit_the_site() {
    use crate::budget::{points_fit, NATIVE_BUDGET_MB, WASM_BUDGET_MB};
    // the largest block the header may claim: 16 + 4 n bytes under 64 MB, a stored stream of 24 bytes
    let n = ((1usize << 26) - 16) / 4;
    let (site, app) = (WASM_BUDGET_MB << 20, NATIVE_BUDGET_MB << 20);
    assert_eq!(
        points_fit(n, super::PROFILE_POINT, site).unwrap_err().key,
        "error.memoryBudget"
    );
    assert!(points_fit(n, super::PROFILE_POINT, app).is_ok());
    // a profile of the size real Q-TOF scans have reads on both
    assert!(points_fit(400_000, super::PROFILE_POINT, site).is_ok());
}

fn visit(q1: f64, polarity: i32, time_min: f64) -> crate::agilent::scan::ScanRec {
    crate::agilent::scan::ScanRec {
        ordinal: 0,
        id: 1,
        method_id: 1,
        segment: 0,
        time_min,
        level: 1,
        scan_type: 256,
        tic: 0.0,
        base_mz: 0.0,
        base_value: 0.0,
        cycle: 1,
        ion_mode: 0,
        polarity,
        fragmentor: 0.0,
        collision_energy: None,
        mz_of_interest: q1,
        format: 3,
        offset: 0,
        bytes: 0,
        uncompressed: None,
        points: 1,
        max_y: 0.0,
        extra: Vec::new(),
    }
}

#[test]
fn an_srm_trace_carries_the_polarity_of_its_visits_and_two_polarities_stay_apart() {
    use super::Srm;
    let mut srm = Srm::default();
    // one transition seen in both polarities, one in a visit that does not say (code 7), one positive
    for (q1, code, t) in [
        (300.0, 0, 0.1),
        (300.0, 1, 0.2),
        (400.0, 7, 0.1),
        (500.0, 0, 0.1),
    ] {
        let r = visit(q1, code, t);
        let pol = match r.polarity {
            0 => 1,
            1 => -1,
            _ => 0,
        };
        srm.add(&r, pol, &[100.0], &[5.0]);
    }
    let ids: Vec<String> = srm.finish(0).into_iter().map(|c| c.id).collect();
    assert_eq!(
        ids,
        [
            "SRM SIC Q1=300 Q3=100 polarity=negative",
            "SRM SIC Q1=300 Q3=100 polarity=positive",
            "SRM SIC Q1=400 Q3=100",
            "SRM SIC Q1=500 Q3=100 polarity=positive",
        ]
    );
}
