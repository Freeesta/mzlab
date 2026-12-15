//! Text of one line of a library file: UTF-8, or else Windows-1252. Old exports (GNPS, MoNA) write «²» and «é» as single bytes; read as UTF-8 they would
//! lose the character, and a name such as «tetracyclo[7.6.1.0²,⁷…]» would reach the table with question marks.

use std::borrow::Cow;

/// The characters of Windows-1252 at 0x80..=0x9F; the five bytes it leaves undefined give U+FFFD.
const C1: [char; 32] = [
    '€', '\u{fffd}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{fffd}', 'Ž',
    '\u{fffd}', '\u{fffd}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{fffd}',
    'ž', 'Ÿ',
];

/// `bytes` as text: valid UTF-8 as it is, anything else byte by byte as Windows-1252 (Latin-1 plus the printable C1 range).
pub(super) fn decode_line(bytes: &[u8]) -> Cow<'_, str> {
    match std::str::from_utf8(bytes) {
        Ok(s) => Cow::Borrowed(s),
        Err(_) => Cow::Owned(
            bytes
                .iter()
                .map(|&b| match b {
                    0x80..=0x9f => C1.get(usize::from(b - 0x80)).copied().unwrap_or('\u{fffd}'),
                    _ => char::from(b),
                })
                .collect(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::decode_line;

    #[test]
    fn utf8_is_kept_and_single_bytes_are_windows_1252() {
        assert_eq!(decode_line("NAME=0²,⁷".as_bytes()), "NAME=0²,⁷");
        assert_eq!(
            decode_line(b"NAME=0\xb2,caf\xe9 \x96 x"),
            "NAME=0²,café – x"
        );
    }
}
