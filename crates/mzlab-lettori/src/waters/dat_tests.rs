// The tests of dat.rs: the fast paths give what the plain ones gave.
use super::*;

#[test]
fn a_power_of_two_from_its_bits_is_the_one_powi_gives() {
    for e in -30..=31 {
        assert_eq!(pow2(e).to_bits(), 2f64.powi(e).to_bits(), "2^{e}");
    }
}

/// xorshift64: invented records, the same at every run.
fn next(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s
}

#[test]
fn a_record_is_sound_exactly_when_it_is_read() {
    let mut s = 0x9E37_79B9_7F4A_7C15u64;
    for c in [Encoding::A, Encoding::D, Encoding::E] {
        let (mut ok, mut bad) = (0, 0);
        for round in 0..200_000 {
            let mut r = [0u8; 12];
            r[..8].copy_from_slice(&next(&mut s).to_le_bytes());
            r[8..].copy_from_slice(&next(&mut s).to_le_bytes()[..4]);
            // random words are almost never sound: force the marker bits on in most rounds, and an empty intensity in some
            if round % 4 != 0 {
                match c {
                    Encoding::A => {
                        r[2] &= 0xF0;
                        r[5] |= 0x80;
                    }
                    _ => {
                        r[2] = (r[2] | 0x10) & !0x20;
                        r[7] |= 0x04;
                    }
                }
            }
            if round % 7 == 0 {
                r[0] = 0;
                r[1] = 0;
                r[2] &= 0xE0;
            }
            let r = &r[..c.width()];
            let read = point(c, r).is_ok();
            assert_eq!(sound(c, r), read, "{c:?} {r:?}");
            if read {
                ok += 1
            } else {
                bad += 1
            }
        }
        assert!(ok > 1000 && bad > 1000, "{c:?}: {ok} read, {bad} refused");
    }
}
