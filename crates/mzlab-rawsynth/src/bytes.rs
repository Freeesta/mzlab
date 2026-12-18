//! Little-endian writers shared by the parts of a file.

pub(crate) fn put_u16(b: &mut Vec<u8>, x: u16) {
    b.extend(x.to_le_bytes());
}
pub(crate) fn put_u32(b: &mut Vec<u8>, x: u32) {
    b.extend(x.to_le_bytes());
}
pub(crate) fn put_u64(b: &mut Vec<u8>, x: u64) {
    b.extend(x.to_le_bytes());
}
pub(crate) fn put_f32(b: &mut Vec<u8>, x: f32) {
    b.extend(x.to_le_bytes());
}
pub(crate) fn put_f64(b: &mut Vec<u8>, x: f64) {
    b.extend(x.to_le_bytes());
}

/// `s` in UTF-16, padded with zeros (or cut) to `bytes`.
pub(crate) fn utf16(s: &str, bytes: usize) -> Vec<u8> {
    let mut b: Vec<u8> = s.encode_utf16().flat_map(u16::to_le_bytes).collect();
    b.resize(bytes, 0);
    b
}

/// A string as the format stores it: its length in UTF-16 units, then the units.
pub(crate) fn pascal(s: &str) -> Vec<u8> {
    let u: Vec<u16> = s.encode_utf16().collect();
    let mut b = (u.len() as u32).to_le_bytes().to_vec();
    b.extend(u.iter().flat_map(|x| x.to_le_bytes()));
    b
}
