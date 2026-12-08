//! Numpress arrays rewritten as plain ones: the length each array is decoded against.
use super::*;

/// An array whose `arrayLength` is longer than the `defaultArrayLength` of its spectrum (mzML allows it) decodes all its values.
#[test]
fn an_array_length_of_its_own_overrides_the_default_one() {
    let values = [100.0, 200.5, 301.25];
    let np = numpress::encode_linear(&values, numpress::linear_fixed_point(&values));
    let text = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, np);
    let xml = format!(
        "<spectrum defaultArrayLength=\"2\"><binaryDataArrayList count=\"1\"><binaryDataArray arrayLength=\"3\" encodedLength=\"{}\">\
         <cvParam cvRef=\"MS\" accession=\"MS:1002312\" name=\"MS-Numpress linear prediction compression\" value=\"\"/>\
         <cvParam cvRef=\"MS\" accession=\"MS:1000514\" name=\"m/z array\" value=\"\"/><binary>{text}</binary></binaryDataArray></binaryDataArrayList></spectrum>",
        text.len()
    );
    let out = rewrite(xml.as_bytes(), &Limits::sito()).unwrap();
    let out = std::str::from_utf8(&out).unwrap();
    let b = &out[out.find("<binary>").unwrap() + 8..out.find("</binary>").unwrap()];
    let raw = base64::Engine::decode(&base64::engine::general_purpose::STANDARD, b).unwrap();
    let got: Vec<f64> = raw
        .chunks_exact(8)
        .map(|c| f64::from_le_bytes(c.try_into().unwrap()))
        .collect();
    assert_eq!(got.len(), 3);
    for (g, v) in got.iter().zip(values) {
        assert!((g - v).abs() < 1e-6, "{g} {v}");
    }
}
