//! A chromatogram of an mzML is decoded with the terms its arrays really carry, as a spectrum is: terms that come from a `referenceableParamGroupRef`,
//! single-quoted attributes and the time unit (minute, second, millisecond, hour). Every twin of the inline-minute file gives its channel ids and points.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use base64::Engine;
use mzlab_core::mzmlhead::Mzml;
use std::io::Write;

/// Time in minutes of the six points; the intensities are small whole numbers, exact in 32-bit float.
const T: [f32; 6] = [0.125, 0.25, 0.375, 0.5, 0.625, 0.75];
const Y: [f32; 6] = [1.0, 2.0, 900.0, 300.0, 40.0, 5.0];

fn zb64(v: &[f32]) -> String {
    let raw: Vec<u8> = v.iter().flat_map(|x| x.to_le_bytes()).collect();
    let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    z.write_all(&raw).unwrap();
    base64::engine::general_purpose::STANDARD.encode(z.finish().unwrap())
}

/// How the file says what its arrays are.
#[derive(Clone, Copy, PartialEq)]
struct Twin {
    /// the number type and zlib terms (and the SRM term) come from a `referenceableParamGroup`
    group: bool,
    /// attributes in single quotes
    quote: bool,
    /// the unit of the time array and its factor from minutes
    unit: (&'static str, &'static str, f32),
    /// the precision term is left out
    no_precision: bool,
    /// the intensity array has one point less
    short: bool,
}

const MINUTE: (&str, &str, f32) = ("UO:0000031", "minute", 1.0);
const SECOND: (&str, &str, f32) = ("UO:0000010", "second", 60.0);
const MILLI: (&str, &str, f32) = ("UO:0000028", "millisecond", 60_000.0);
const HOUR: (&str, &str, f32) = ("UO:0000032", "hour", 1.0 / 60.0);

const INLINE: Twin = Twin {
    group: false,
    quote: false,
    unit: MINUTE,
    no_precision: false,
    short: false,
};

fn file(w: Twin) -> Vec<u8> {
    let (acc, name, k) = w.unit;
    let times: Vec<f32> = T.iter().map(|t| t * k).collect();
    let ys: &[f32] = if w.short { &Y[..5] } else { &Y };
    let terms = |precision: bool| {
        if w.group {
            "<referenceableParamGroupRef ref=\"gz\"/>".to_string()
        } else {
            let p = if precision {
                "<cvParam cvRef=\"MS\" accession=\"MS:1000521\" name=\"32-bit float\"/>"
            } else {
                ""
            };
            format!("{p}<cvParam cvRef=\"MS\" accession=\"MS:1000574\" name=\"zlib compression\"/>")
        }
    };
    let header = if w.group {
        let p = if w.no_precision {
            ""
        } else {
            "<cvParam cvRef=\"MS\" accession=\"MS:1000521\" name=\"32-bit float\"/>"
        };
        format!(
            "<referenceableParamGroupList count=\"2\"><referenceableParamGroup id=\"gz\">{p}<cvParam cvRef=\"MS\" accession=\"MS:1000574\" name=\"zlib compression\"/></referenceableParamGroup>\
             <referenceableParamGroup id=\"gsrm\"><cvParam cvRef=\"MS\" accession=\"MS:1001473\" name=\"selected reaction monitoring chromatogram\"/></referenceableParamGroup></referenceableParamGroupList>"
        )
    } else {
        String::new()
    };
    let srm = if w.group {
        "<referenceableParamGroupRef ref=\"gsrm\"/>"
    } else {
        "<cvParam cvRef=\"MS\" accession=\"MS:1001473\" name=\"selected reaction monitoring chromatogram\"/>"
    };
    let text = format!(
        "<?xml version=\"1.0\"?><mzML>{header}<run id=\"r\"><chromatogramList count=\"1\">\n\
         <chromatogram index=\"0\" id=\"SRM SIC Q1=300.1 Q3=150.2 CE=20\" defaultArrayLength=\"6\">{srm}<binaryDataArrayList count=\"2\">\
         <binaryDataArray encodedLength=\"0\">{}<cvParam cvRef=\"MS\" accession=\"MS:1000595\" name=\"time array\" unitCvRef=\"UO\" unitAccession=\"{acc}\" unitName=\"{name}\"/><binary>{}</binary></binaryDataArray>\
         <binaryDataArray encodedLength=\"0\">{}<cvParam cvRef=\"MS\" accession=\"MS:1000515\" name=\"intensity array\"/><binary>{}</binary></binaryDataArray>\
         </binaryDataArrayList></chromatogram>\n</chromatogramList></run></mzML>\n",
        terms(!w.no_precision),
        zb64(&times),
        terms(!w.no_precision),
        zb64(ys),
    );
    let text = if w.quote {
        text.replace('"', "'")
    } else {
        text
    };
    text.into_bytes()
}

type Points = Vec<(String, String, Vec<f64>, Vec<f64>)>;

/// (id, kind, minutes, intensity) of every channel, read the three ways the app and the CLI read one.
fn read(data: Vec<u8>) -> mzlab_core::Result<Points> {
    let size = data.len() as u64;
    let mut m = Mzml::new(data, size);
    let list = m.chromatograms(0)?;
    let mut out = vec![];
    for c in &list {
        let (t, y) = m.chromatogram(c)?;
        let mut each = vec![];
        m.chromatograms_each(&[c], |_, p| each.push(p))?;
        assert_eq!(each, vec![(t.clone(), y.clone())], "{}", c.id);
        let mut times = vec![];
        m.chromatograms_times(&[c], |t| times.push(t))?;
        assert_eq!(times, vec![t.clone()], "times of {}", c.id);
        out.push((c.id.clone(), c.kind.clone(), t, y));
    }
    Ok(out)
}

fn close(a: &[f64], b: &[f64], what: &str) {
    assert_eq!(a.len(), b.len(), "{what}");
    for (x, y) in a.iter().zip(b) {
        assert!(
            (x - y).abs() <= 1e-6 * y.abs().max(1.0),
            "{what}: {x} vs {y}"
        );
    }
}

#[test]
fn the_inline_minute_file_gives_its_six_points() {
    let got = read(file(INLINE)).unwrap();
    assert_eq!(got.len(), 1);
    assert_eq!(
        (got[0].0.as_str(), got[0].1.as_str()),
        ("SRM SIC Q1=300.1 Q3=150.2 CE=20", "srm")
    );
    close(&got[0].2, &T.map(f64::from), "time");
    close(&got[0].3, &Y.map(f64::from), "intensity");
}

#[test]
fn a_twin_gives_the_points_and_the_channel_ids_of_the_inline_minute_file() {
    let want = read(file(INLINE)).unwrap();
    let twins = [
        (
            "param group",
            Twin {
                group: true,
                ..INLINE
            },
        ),
        (
            "single quotes",
            Twin {
                quote: true,
                ..INLINE
            },
        ),
        (
            "param group in single quotes",
            Twin {
                group: true,
                quote: true,
                ..INLINE
            },
        ),
        (
            "second",
            Twin {
                unit: SECOND,
                ..INLINE
            },
        ),
        (
            "millisecond",
            Twin {
                unit: MILLI,
                ..INLINE
            },
        ),
        (
            "hour",
            Twin {
                unit: HOUR,
                ..INLINE
            },
        ),
        (
            "millisecond in a param group with single quotes",
            Twin {
                group: true,
                quote: true,
                unit: MILLI,
                ..INLINE
            },
        ),
    ];
    for (name, w) in twins {
        let got = read(file(w)).unwrap();
        assert_eq!(got.len(), want.len(), "{name}");
        for (g, e) in got.iter().zip(&want) {
            assert_eq!((&g.0, &g.1), (&e.0, &e.1), "{name}: channel");
            close(&g.2, &e.2, &format!("{name}: time"));
            assert_eq!(g.3, e.3, "{name}: intensity");
        }
    }
}

#[test]
fn an_array_that_does_not_say_its_number_type_is_refused_never_guessed() {
    for group in [false, true] {
        let err = read(file(Twin {
            group,
            no_precision: true,
            ..INLINE
        }))
        .unwrap_err();
        assert_eq!(err.key, "err.file.mzmlPrecision", "group {group}");
    }
}

#[test]
fn arrays_of_different_lengths_are_refused_never_cut_to_the_shorter() {
    let err = read(file(Twin {
        short: true,
        ..INLINE
    }))
    .unwrap_err();
    assert_eq!(err.key, "err.file.mzmlLengths");
}
