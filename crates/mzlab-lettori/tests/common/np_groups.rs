//! The numpress mzML of the param-group tests: the same file with its level, polarity, precision and numpress terms inline and in `referenceableParamGroup`s.
use super::*;
use mzlab_core::numpress::Np;

const NUMPRESS: [&str; 6] = [
    "MS:1002312",
    "MS:1002313",
    "MS:1002314",
    "MS:1002746",
    "MS:1002747",
    "MS:1002748",
];

fn cv(acc: &str, name: &str, value: &str) -> String {
    if value.is_empty() {
        format!("<cvParam cvRef=\"MS\" accession=\"{acc}\" name=\"{name}\"/>")
    } else {
        format!("<cvParam cvRef=\"MS\" accession=\"{acc}\" name=\"{name}\" value=\"{value}\"/>")
    }
}

/// The numpress file with negative polarity, and its twin whose level, polarity, precision and numpress terms stand in groups.
pub fn twins(intensities: Np, zlib: bool) -> (Vec<u8>, Vec<u8>) {
    let cod = Cod::Np { intensities, zlib };
    let base = String::from_utf8(mzml_di(&scans(), cod, None)).unwrap();
    let positive = cv("MS:1000130", "positive scan", "");
    let negative = cv("MS:1000129", "negative scan", "");
    let inline = base.replace(&positive, &negative);
    let mut grouped = inline.clone();
    let mut groups = String::new();
    let mut put = |id: &str, term: String| {
        grouped = grouped.replace(
            &term,
            &format!("<referenceableParamGroupRef ref=\"{id}\"/>"),
        );
        groups += &format!("<referenceableParamGroup id=\"{id}\">{term}</referenceableParamGroup>");
    };
    for level in ["1", "2"] {
        put(&format!("L{level}"), cv("MS:1000511", "ms level", level));
    }
    put("NEG", negative);
    put("F64", cv("MS:1000523", "64-bit float", ""));
    for acc in NUMPRESS {
        put(&format!("NP{acc}"), cv(acc, "numpress", ""));
    }
    let end = "</referenceableParamGroup></referenceableParamGroupList>";
    assert!(grouped.contains(end));
    let grouped = grouped
        .replace(
            "referenceableParamGroupList count=\"1\"",
            "referenceableParamGroupList count=\"9\"",
        )
        .replace(
            end,
            &format!("</referenceableParamGroup>{groups}</referenceableParamGroupList>"),
        );
    (inline.into_bytes(), grouped.into_bytes())
}
