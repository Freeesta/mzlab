//! The writer of the feature card: raw text, escaped text and numbers with fixed decimals, without `format!` or the float formatting of `core::fmt` (the page
//! is drawn in a `.wasm` of the site, where both cost kilobytes).

/// The page being written: raw text, escaped text and numbers with fixed decimals. Never inlined: one call each instead of a copy of `push_str` per piece.
#[derive(Default)]
pub struct H(pub(crate) String);

impl H {
    #[inline(never)]
    pub(crate) fn t(&mut self, s: &str) -> &mut Self {
        self.0.push_str(s);
        self
    }
    /// Text that can sit in HTML text and attribute values.
    #[inline(never)]
    pub(crate) fn e(&mut self, s: &str) -> &mut Self {
        for c in s.chars() {
            match c {
                '&' => self.0.push_str("&amp;"),
                '<' => self.0.push_str("&lt;"),
                '>' => self.0.push_str("&gt;"),
                '"' => self.0.push_str("&quot;"),
                _ => self.0.push(c),
            }
        }
        self
    }
    /// A whole number.
    #[inline(never)]
    pub(crate) fn i(&mut self, mut n: u64) -> &mut Self {
        let mut d = [0u8; 20];
        let mut k = d.len();
        loop {
            k -= 1;
            d[k] = b'0' + (n % 10) as u8;
            n /= 10;
            if n == 0 {
                break;
            }
        }
        for b in &d[k..] {
            self.0.push(char::from(*b));
        }
        self
    }
    /// A number with `d` decimals (half away from zero), `–` when there is none.
    #[inline(never)]
    pub(crate) fn n(&mut self, v: Option<f64>, d: u32) -> &mut Self {
        let Some(x) = v.filter(|x| x.is_finite()) else {
            return self.t("–");
        };
        let p = 10u64.pow(d);
        let m = (x.abs() * p as f64).round();
        if m >= 1.8e19 {
            return self.t(if x < 0.0 { "-∞" } else { "∞" });
        }
        let m = m as u64;
        if x < 0.0 && m != 0 {
            self.t("-");
        }
        self.i(m / p);
        if d > 0 {
            self.t(".");
            let f = m % p;
            let mut q = p / 10;
            while q > 1 && f < q {
                self.t("0");
                q /= 10;
            }
            self.i(f);
        }
        self
    }
    #[inline(never)]
    pub(crate) fn p(&mut self, muted: bool) -> &mut Self {
        self.t(if muted { "<p class=\"m\">" } else { "<p>" })
    }
}
