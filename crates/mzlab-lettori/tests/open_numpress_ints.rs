//! A numpress array whose number type is an integer (MSConvert and MZmine write "32-bit integer" next to Numpress Pic for intensities): the rewrite
//! into plain 64-bit floats drops that term too, or the engine would read the floats as integers (twice as many values as m/z).
#![cfg(feature = "aperti")]

mod common;

use common::*;
use mzlab_core::numpress::Np;

#[test]
fn an_integer_numpress_array_reads_like_the_float_one() {
    let scan = scans();
    for (acc, name) in [
        ("MS:1000519", "32-bit integer"),
        ("MS:1000522", "64-bit integer"),
    ] {
        for zlib in [false, true] {
            let float = mzml_di(
                &scan,
                Cod::Np {
                    intensities: Np::Pic,
                    zlib,
                },
                None,
            );
            let pic = if zlib { "MS:1002747" } else { "MS:1002313" };
            // the intensity arrays only: the number term written just before their numpress term
            let int = String::from_utf8(float.clone()).unwrap().replace(
                &format!("accession=\"MS:1000523\" name=\"64-bit float\"/><cvParam cvRef=\"MS\" accession=\"{pic}\""),
                &format!("accession=\"{acc}\" name=\"{name}\"/><cvParam cvRef=\"MS\" accession=\"{pic}\""),
            );
            assert_ne!(int.as_bytes(), &float[..], "the twin has integer terms");
            let (mut a, mut b) = (open(float), open(int.into_bytes()));
            for k in 0..scan.len() {
                let (s, t) = (a.scan(0, k).unwrap(), b.scan(0, k).unwrap());
                assert_eq!(s.mz, t.mz, "{name} {zlib} scan {k}");
                assert_eq!(
                    (&s.intensity, &s.wide),
                    (&t.intensity, &t.wide),
                    "{name} {zlib} scan {k}"
                );
            }
        }
    }
}
