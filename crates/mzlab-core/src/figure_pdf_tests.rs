//! Verify scientific fixtures, physical scaling and the byte offsets that
//! allow readers to load the document without repairing its cross-reference.

use super::{encode, PdfError};
use crate::figure_scene::{Primitive, Scene, SceneError};

fn plot(text: &str, points: &[(f64, f64)], dpi: u32) -> Result<Vec<u8>, PdfError> {
    let primitives = [
        Primitive::Polyline {
            points: &[(40., 50.), (40., 290.), (685., 290.)],
            width: 2.,
            color: [0; 3],
        },
        Primitive::Polyline {
            points,
            width: 2.,
            color: [0, 114, 178],
        },
        Primitive::Label {
            at: (40., 30.),
            text,
            size: 18.,
            color: [0; 3],
        },
    ];
    encode(
        &Scene {
            width: 720,
            height: 360,
            background: None,
            primitives: &primitives,
        },
        dpi,
    )
}

const SPECTRUM: &[(f64, f64)] = &[
    (40., 290.),
    (183., 290.),
    (183., 85.),
    (183., 290.),
    (470., 290.),
    (470., 315.),
    (470., 290.),
    (660., 290.),
];
const CHROM: &[(f64, f64)] = &[
    (40., 290.),
    (130., 308.),
    (240., 290.),
    (315., 70.),
    (380., 290.),
    (660., 290.),
];

#[test]
fn vector_science() {
    for (label, points, peak, below, hex) in [
        (
            "m/z 184.0733",
            SPECTRUM,
            "183.000 85.000 l",
            "470.000 315.000 l",
            "6D2F7A203138342E30373333",
        ),
        (
            "RT 3.125 min",
            CHROM,
            "315.000 70.000 l",
            "130.000 308.000 l",
            "525420332E313235206D696E",
        ),
    ] {
        let bytes = plot(label, points, 72).unwrap();
        assert_eq!(bytes, plot(label, points, 72).unwrap());
        let pdf = String::from_utf8(bytes).unwrap();
        assert!(pdf.contains("/MediaBox [0 0 720.000000 360.000000]"));
        assert!(pdf.contains(peak) && pdf.contains(below));
        assert!(pdf.contains(&format!("<{hex}> Tj")));
        assert!(!pdf.contains("/Image") && !pdf.contains("/FontFile"));
    }
}

#[test]
fn scale_and_offsets() {
    let pdf = String::from_utf8(plot("A", CHROM, 300).unwrap()).unwrap();
    assert!(pdf.contains("/MediaBox [0 0 172.800000 86.400000]"));
    assert!(pdf.contains("0.2400000000 0 0 -0.2400000000 0 86.400000 cm"));
    let xref: usize = pdf
        .split_once("startxref\n")
        .unwrap()
        .1
        .lines()
        .next()
        .unwrap()
        .parse()
        .unwrap();
    assert!(pdf[xref..].starts_with("xref\n0 7\n"));
    for (i, row) in pdf[xref..].lines().skip(3).take(6).enumerate() {
        let pos: usize = row[..10].parse().unwrap();
        assert_eq!(row.len(), 19);
        assert!(pdf[pos..].starts_with(&format!("{} 0 obj\n", i + 1)));
    }
    let stream = pdf
        .split_once("\nstream\n")
        .unwrap()
        .1
        .split_once("endstream")
        .unwrap()
        .0;
    assert!(pdf.contains(&format!("6 0 obj\n{}\nendobj", stream.len())));
}

#[test]
fn refuse_invalid_or_unrepresentable_input() {
    for dpi in [0, 1, 8641, u32::MAX] {
        assert_eq!(plot("A", CHROM, dpi), Err(PdfError::PageSize));
    }
    assert!(plot("A", CHROM, 8640).is_ok());
    assert_eq!(plot("µg", CHROM, 72), Err(PdfError::UnsupportedText));
    assert_eq!(
        plot("A", &[], 72),
        Err(PdfError::Scene(SceneError::Geometry))
    );
    let pdf = String::from_utf8(plot(") Tj ET /Launch (", CHROM, 72).unwrap()).unwrap();
    assert!(!pdf.contains("/Launch"));
    assert_eq!(pdf.matches(" Tj ET").count(), 1);
}
