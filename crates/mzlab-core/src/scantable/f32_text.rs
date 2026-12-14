//! Shortest text of an `f64` that is an `f32` widened (an m/z read from a vendor file), by exact `u128` arithmetic.
//! `format!("{v:?}")` falls back to the slow bignum path on these values (their shortest form is often a tie between
//! two 16-digit strings); this gives the same bytes, and `None` (use `format!`) for anything outside its range.

/// Powers of ten up to 10^38 are what `u128` holds; the ones used here stop at 10^25.
const P10: [u128; 27] = {
    let mut t = [1u128; 27];
    let mut i = 1;
    while i < 27 {
        t[i] = t[i - 1] * 10;
        i += 1;
    }
    t
};

/// Appends the text of `v` as `format!("{v:?}")` would write it and returns true, or returns false when `v` is not a
/// widened `f32` of the range handled (plain notation, 2^-25 <= |v| < 2^24, not an integer).
pub fn push_widened_f32(out: &mut String, v: f64) -> bool {
    let f = v as f32;
    if f as f64 != v || !f.is_normal() {
        return false;
    }
    if v.abs() < 1e-4 {
        return false; // the standard formatting switches to exponent notation here
    }
    let bits = f.to_bits();
    let neg = bits >> 31 != 0;
    let e = ((bits >> 23) & 0xff) as i32 - 127; // v = m * 2^(e-23), m has 24 bits
    let mut m = ((bits & 0x7f_ffff) | 0x80_0000) as u128;
    let mut q = e - 23;
    let tz = m.trailing_zeros() as i32;
    m >>= tz;
    q += tz;
    if m == 1 || !(-25..0).contains(&q) {
        return false;
    }
    let k = (-q) as usize;
    // exact decimal: v = n * 10^-k, n = m * 5^k, odd, so it has no trailing zero
    let n = m * 5u128.pow(k as u32);
    let d = digits(n);
    let (s, x) = if d <= 15 {
        (n, -(k as i32))
    } else {
        // half a unit in the last place of the f64, in units of 10^-k: 10^k / 2^(53 - e); the f32 mantissa is even
        // after widening, so the ends of the interval round to v and belong to it
        let sh = (53 - e) as u32;
        let near = |l: u128| l.leading_zeros() > sh && l << sh <= P10[k];
        // the closest n-digit candidate within the interval, for `r` digits dropped; a longer one always exists when a shorter one does
        let at = |r: usize| {
            let p = P10[r];
            let (h, l) = (n / p, n % p);
            let (lo_ok, hi_ok) = (near(l), near(p - l));
            // the closest of the two; on a tie the upper one, as the standard formatting does
            (lo_ok || hi_ok).then(|| {
                if lo_ok && (!hi_ok || l < p - l) {
                    h
                } else {
                    h + 1
                }
            })
        };
        // the shortest text is almost always 16 or 17 digits: start there, so that a value costs two or three divisions
        let mut r = d - 16;
        let mut found = at(r);
        if found.is_some() {
            while r + 1 < d {
                match at(r + 1) {
                    Some(c) => {
                        found = Some(c);
                        r += 1;
                    }
                    None => break,
                }
            }
        } else {
            while found.is_none() && r > 0 {
                r -= 1;
                found = at(r);
            }
        }
        let found = found.map(|c| (c, r as i32 - k as i32));
        found.unwrap_or((n, -(k as i32)))
    };
    emit(out, neg, s, x)
}

fn digits(n: u128) -> usize {
    P10.iter().take_while(|&&p| p <= n).count()
}

/// `s * 10^x` in plain notation with at least one decimal, trailing zeros of `s` dropped.
fn emit(out: &mut String, neg: bool, mut s: u128, mut x: i32) -> bool {
    let mut buf = [b'0'; 40];
    let mut i = buf.len();
    if let Ok(mut w) = u64::try_from(s) {
        // 64-bit divisions: the usual case (17 digits or fewer)
        while w.is_multiple_of(10) {
            w /= 10;
            x += 1;
        }
        while w > 0 {
            i -= 1;
            buf[i] = b'0' + (w % 10) as u8;
            w /= 10;
        }
    } else {
        while s.is_multiple_of(10) {
            s /= 10;
            x += 1;
        }
        while s > 0 {
            i -= 1;
            buf[i] = b'0' + (s % 10) as u8;
            s /= 10;
        }
    }
    // ASCII digits only
    let t = std::str::from_utf8(&buf[i..]).unwrap_or("0");
    if neg {
        out.push('-');
    }
    if x >= 0 {
        out.push_str(t);
        out.extend(std::iter::repeat_n('0', x as usize));
        out.push_str(".0");
    } else {
        let frac = (-x) as usize;
        if frac >= t.len() {
            out.push_str("0.");
            out.extend(std::iter::repeat_n('0', frac - t.len()));
            out.push_str(t);
        } else {
            out.push_str(&t[..t.len() - frac]);
            out.push('.');
            out.push_str(&t[t.len() - frac..]);
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::push_widened_f32;

    fn same(f: f32) {
        let v = f as f64;
        let mut s = String::new();
        if push_widened_f32(&mut s, v) {
            assert_eq!(s, format!("{v:?}"), "bits {:#x}", f.to_bits());
        }
    }

    /// Every f32 bit pattern of a stride, so the sample covers all exponents; `MZLAB_F32_STRIDE=1` checks all 4 billion.
    #[test]
    fn same_bytes_as_the_standard_formatting() {
        let stride: u64 = std::env::var("MZLAB_F32_STRIDE")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(1009);
        let mut b = 0u64;
        while b < 1 << 32 {
            same(f32::from_bits(b as u32));
            b += stride;
        }
    }

    #[test]
    fn typical_values() {
        for f in [
            524.21f32, 0.1, 12.5, 100.0, 1234.5678, 0.0001, 3.0e-5, 8388607.5, -445.12033,
        ] {
            same(f);
        }
    }

    /// Timing against the standard formatting: `cargo test --release -p mzlab-core f32_text_speed -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn f32_text_speed() {
        let vals: Vec<f64> = (0..200_000u32)
            .map(|i| (100.0f32 + i as f32 * 0.00731 + 0.000123) as f64)
            .collect();
        let t = std::time::Instant::now();
        let mut n = 0;
        for v in &vals {
            n += format!("{v:?}").len();
        }
        let a = t.elapsed();
        let t = std::time::Instant::now();
        let mut s = String::new();
        for v in &vals {
            s.clear();
            push_widened_f32(&mut s, *v);
            n += s.len();
        }
        println!("standard {a:?}, exact {:?} ({n})", t.elapsed());
    }
}
