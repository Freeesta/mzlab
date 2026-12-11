//! MS-Numpress arrays of one spectrum or chromatogram (the bytes of one `<spectrum>`/`<chromatogram>` element) rewritten as plain 64-bit arrays,
//! so that the engine's mzML parser (`mzml::parse`, `Mzml::chromatogram`), which does not know numpress, reads them unchanged.

use std::borrow::Cow;

use mzlab_core::error::{Error, Result};
use mzlab_core::numpress;
use mzlab_core::readers::Limits;

const FULL: [&str; 6] = [
    "MS:1002312",
    "MS:1002313",
    "MS:1002314",
    "MS:1002746",
    "MS:1002747",
    "MS:1002748",
];
/// The cvParams of an array that say how it is stored: they are replaced by "64-bit float" and "no compression".
const SHAPE: [&str; 6] = [
    "MS:1000574",
    "MS:1000521",
    "MS:1000523",
    "MS:1000576",
    "MS:1000519",
    "MS:1000522",
];

fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let key = format!(" {name}=\"");
    let da = tag.find(&key)? + key.len();
    let until = tag[da..].find('"')?;
    tag.get(da..da + until)
}

fn error(why: &str) -> Error {
    Error::new("err.file.xml").with("detail", why)
}

/// The terms of the group `id` in the file header `head` (empty when there is none).
fn group<'a>(head: &'a str, id: &str) -> &'a str {
    let mut rest = head;
    while let Some(i) = rest.find("<referenceableParamGroup ") {
        rest = &rest[i + 1..];
        let Some(e) = rest.find('>') else { break };
        if attribute(&rest[..e], "id") == Some(id) && !rest[..e].ends_with('/') {
            let body = &rest[e + 1..];
            return body
                .find("</referenceableParamGroup>")
                .map_or("", |n| &body[..n]);
        }
    }
    ""
}

/// `xml` with each `referenceableParamGroupRef` replaced by the terms of its group in `head`, where it stands (as `spechead` replays it; an unknown one adds nothing).
pub fn expand(xml: Vec<u8>, head: &str) -> Vec<u8> {
    const REF: &str = "<referenceableParamGroupRef";
    let Ok(s) = std::str::from_utf8(&xml) else {
        return xml;
    };
    if !s.contains(REF) {
        return xml;
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find(REF) {
        out.push_str(&rest[..i]);
        rest = &rest[i + REF.len()..];
        let e = rest.find('>').map_or(rest.len(), |e| e + 1);
        out.push_str(group(head, attribute(&rest[..e], "ref").unwrap_or("")));
        rest = &rest[e..];
    }
    out.push_str(rest);
    out.into_bytes()
}

/// `xml` with every numpress array decoded and written as a plain 64-bit one (borrowed when it has none).
pub fn rewrite<'a>(xml: &'a [u8], limits: &Limits) -> Result<Cow<'a, [u8]>> {
    let Ok(s) = std::str::from_utf8(xml) else {
        return Ok(Cow::Borrowed(xml));
    };
    if !FULL.iter().any(|a| s.contains(a)) {
        return Ok(Cow::Borrowed(xml));
    }
    let expected = s
        .find("defaultArrayLength=\"")
        .and_then(|i| attribute(s.get(i.saturating_sub(1)..)?, "defaultArrayLength"))
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(0);
    let mut out = String::with_capacity(s.len());
    let mut da = 0usize;
    while let Some(rel) = s[da..].find("<binaryDataArray") {
        let a = da + rel;
        let after = s.as_bytes().get(a + "<binaryDataArray".len()).copied();
        if !matches!(after, Some(b' ' | b'>' | b'\n' | b'\r' | b'\t')) {
            // `<binaryDataArrayList`
            out.push_str(&s[da..a + 1]);
            da = a + 1;
            continue;
        }
        let fine = s[a..]
            .find("</binaryDataArray>")
            .map(|e| a + e + "</binaryDataArray>".len())
            .ok_or_else(|| error("unclosed binaryDataArray"))?;
        out.push_str(&s[da..a]);
        out.push_str(&block(&s[a..fine], expected, limits)?);
        da = fine;
    }
    out.push_str(&s[da..]);
    Ok(Cow::Owned(out.into_bytes()))
}

/// One `<binaryDataArray>`; unchanged when it is not numpress. Its own `arrayLength`, when it has one, overrides the `defaultArrayLength` of the spectrum.
fn block<'a>(b: &'a str, expected: usize, limits: &Limits) -> Result<Cow<'a, str>> {
    let expected = b
        .find('>')
        .and_then(|e| attribute(&b[..e], "arrayLength"))
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(expected);
    // the cvParams of the array: (start, end, accession)
    let mut cv: Vec<(usize, usize, &str)> = Vec::new();
    let mut da = 0usize;
    while let Some(rel) = b[da..].find("<cvParam") {
        let a = da + rel;
        let fine = a + b[a..].find('>').ok_or_else(|| error("unclosed cvParam"))? + 1;
        cv.push((a, fine, attribute(&b[a..fine], "accession").unwrap_or("")));
        da = fine;
    }
    let Some((np, z)) = cv
        .iter()
        .find_map(|(_, _, acc)| numpress::of_accession(acc))
    else {
        return Ok(Cow::Borrowed(b));
    };
    let zlib = z || cv.iter().any(|(_, _, acc)| *acc == "MS:1000574");
    let (text, bin_a, bin_f) = match b.find("<binary>") {
        Some(i) => {
            let f = b[i..]
                .find("</binary>")
                .ok_or_else(|| error("unclosed binary"))?;
            (
                &b[i + "<binary>".len()..i + f],
                i,
                i + f + "</binary>".len(),
            )
        }
        None => match b.find("<binary/>") {
            Some(i) => ("", i, i + "<binary/>".len()),
            None => return Ok(Cow::Borrowed(b)),
        },
    };
    let values = numpress::decode_text(np, zlib, text, expected)?;
    if (values.len() as u64).saturating_mul(8) > limits.byte {
        return Err(Error::fixed_limit("numpress array", limits.byte));
    }
    let mut out = String::with_capacity(b.len() + values.len() * 11);
    let mut da = 0usize;
    for (a, f, acc) in &cv {
        if *a >= bin_a {
            break;
        }
        if FULL.contains(acc) || SHAPE.contains(acc) {
            out.push_str(&b[da..*a]);
            da = *f;
        }
    }
    out.push_str(&b[da..bin_a]);
    out.push_str(
        "<cvParam cvRef=\"MS\" accession=\"MS:1000523\" name=\"64-bit float\" value=\"\"/>\
         <cvParam cvRef=\"MS\" accession=\"MS:1000576\" name=\"no compression\" value=\"\"/>",
    );
    out.push_str("<binary>");
    out.push_str(&numpress::plain_base64(&values));
    out.push_str("</binary>");
    out.push_str(&b[bin_f..]);
    Ok(Cow::Owned(out))
}

#[cfg(test)]
#[path = "np_rewrite_tests.rs"]
mod tests;

#[cfg(test)]
mod crafted {
    use super::*;

    #[test]
    fn a_multibyte_character_before_the_length_attribute_is_no_panic() {
        let xml =
            "<spectrum é defaultArrayLength=\"3\"><cvParam accession=\"MS:1002312\"/></spectrum>";
        let _ = rewrite(xml.as_bytes(), &Limits::sito());
    }
}
