//! The `expr` reading: the arithmetic of the header calculator (digits, point or comma, `+ - x * × / ÷ ( )` and `Ans`), moved here from `calcola.js`.
//! A recursive descent without `eval`; an error names the token it stopped at.

use super::{Bad, Ctx, Reading};

#[derive(Clone, Copy, PartialEq)]
enum T {
    Num(f64),
    Op(char),
    Open,
    Close,
    Ans,
}

type Tok = (T, (usize, usize));

/// The tokens of `t`, or `None` when a character is not one of an expression.
fn tokens(t: &str) -> Option<Vec<Tok>> {
    let c: Vec<char> = t.chars().collect();
    let (mut i, mut out) = (0, Vec::new());
    while i < c.len() {
        let ch = c[i];
        let one = |tk: T| (tk, (i, i + 1));
        match ch {
            _ if ch.is_whitespace() => {
                i += 1;
                continue;
            }
            '0'..='9' | '.' | ',' => {
                let j = i + c[i..]
                    .iter()
                    .take_while(|x| matches!(x, '0'..='9' | '.' | ','))
                    .count();
                let s: String = c[i..j].iter().collect::<String>().replace(',', ".");
                if s.matches('.').count() > 1 || s == "." {
                    return None;
                }
                out.push((T::Num(s.parse().ok()?), (i, j)));
                i = j;
                continue;
            }
            '+' => out.push(one(T::Op('+'))),
            '-' | '−' | '–' | '—' => out.push(one(T::Op('-'))),
            '*' | 'x' | 'X' | '×' => out.push(one(T::Op('*'))),
            '/' | '÷' => out.push(one(T::Op('/'))),
            '(' => out.push(one(T::Open)),
            ')' => out.push(one(T::Close)),
            'a' | 'A'
                if c.get(i + 1..i + 3)
                    .is_some_and(|r| r.iter().collect::<String>().eq_ignore_ascii_case("ns")) =>
            {
                out.push((T::Ans, (i, i + 3)));
                i += 3;
                continue;
            }
            _ => return None,
        }
        i += 1;
    }
    Some(out)
}

struct P<'a> {
    t: &'a [Tok],
    i: usize,
    end: usize,
    ans: Option<f64>,
    used: bool,
}

type R = Result<f64, Bad>;

fn err(key: &'static str, span: (usize, usize)) -> Bad {
    Bad { prio: 4, key, span }
}

impl P<'_> {
    fn peek(&self) -> Option<Tok> {
        self.t.get(self.i).copied()
    }
    fn factor(&mut self) -> R {
        let Some((tk, sp)) = self.peek() else {
            return Err(err("err.read.exprEnd", (self.end, self.end)));
        };
        self.i += 1;
        match tk {
            T::Op('-') => Ok(-self.factor()?),
            T::Op('+') => self.factor(),
            T::Num(v) => Ok(v),
            T::Ans => {
                self.used = true;
                self.ans.ok_or_else(|| err("err.read.noAns", sp))
            }
            T::Open => {
                let v = self.expr()?;
                match self.peek() {
                    Some((T::Close, _)) => {
                        self.i += 1;
                        Ok(v)
                    }
                    _ => Err(err("err.read.exprClose", sp)),
                }
            }
            _ => Err(err("err.read.exprSign", sp)),
        }
    }
    fn term(&mut self) -> R {
        let mut v = self.factor()?;
        while let Some((T::Op(o @ ('*' | '/')), sp)) = self.peek() {
            self.i += 1;
            let r = self.factor()?;
            if o == '/' && r == 0.0 {
                return Err(err("err.read.divZero", sp));
            }
            v = if o == '*' { v * r } else { v / r };
        }
        Ok(v)
    }
    fn expr(&mut self) -> R {
        let mut v = self.term()?;
        while let Some((T::Op(o @ ('+' | '-')), _)) = self.peek() {
            self.i += 1;
            let r = self.term()?;
            v = if o == '+' { v + r } else { v - r };
        }
        Ok(v)
    }
}

pub(super) fn readings(t: &str, ctx: &Ctx, out: &mut Vec<Reading>, bad: &mut Vec<Bad>) {
    let Some(tk) = tokens(t) else { return };
    // an expression needs an operation: a bare number, or a sign and a number, is a number
    let binary = tk
        .iter()
        .skip(1)
        .filter(|(x, _)| matches!(x, T::Op(_)))
        .count();
    let marked = tk
        .iter()
        .any(|(x, _)| matches!(x, T::Open | T::Close | T::Ans));
    if binary == 0 && !marked {
        return;
    }
    let mut p = P {
        t: &tk,
        i: 0,
        end: t.chars().count(),
        ans: ctx.ans,
        used: false,
    };
    let r = p.expr().and_then(|v| match p.peek() {
        Some((_, sp)) => Err(err(
            if p.t[p.i].0 == T::Close {
                "err.read.exprClose"
            } else {
                "err.read.exprSign"
            },
            sp,
        )),
        None if v.is_finite() => Ok(v),
        None => Err(err("err.read.tooBig", (0, p.end))),
    });
    match r {
        Ok(v) => {
            let plain = binary == 1 && !marked && tk.len() == 3;
            let score = if marked {
                90
            } else if plain {
                60
            } else {
                75
            };
            let mut r = Reading::new("expr", score).n("value", crate::json::round(v, 12));
            if p.used {
                r = r.b("uses_ans", true);
            }
            out.push(r);
        }
        Err(b) => bad.push(b),
    }
}
