//! Shared CLI and WASM input for a frozen figure. The request is {dpi, scene}
//! with externally tagged Polyline and Label primitives. Read points directly,
//! without a JSON tree or a second copy of the coordinates.

use super::{
    pdf, Point, Primitive, Rgb, Scene, MAX_LABEL_BYTES, MAX_POINTS, MAX_PRIMITIVES, MAX_TEXT_BYTES,
};
use crate::error::{Error, Result};
use crate::json::{Value, P};

pub const MAX_INPUT_BYTES: usize = 8 * 1024 * 1024;

#[derive(Debug)]
pub struct Export {
    pub bytes: Vec<u8>,
    pub dpi: u32,
    pub width: u32,
    pub height: u32,
}

fn invalid(reason: &str) -> Error {
    Error::new("err.export.invalid").with("reason", reason)
}

fn syntax() -> Error {
    invalid("invalid_scene")
}

// The index reader accepts extra escape sequences. Only consume a bounded,
// strictly escaped JSON string here, including when reading an object key.
fn string(p: &mut P<'_>, max: usize) -> Result<String> {
    p.ws();
    let start = p.i;
    p.eat(b'"')?;
    while let Some(&b) = p.b.get(p.i) {
        if p.i - start > 6 * max + 1 {
            return Err(invalid("text_limit"));
        }
        p.i += 1;
        match b {
            b'"' => {
                p.i = start;
                let s = p.string()?;
                return if s.len() <= max {
                    Ok(s)
                } else {
                    Err(invalid("text_limit"))
                };
            }
            b'\\' => {
                match p.b.get(p.i) {
                    Some(b'"' | b'\\' | b'/' | b'n' | b'r' | b't' | b'b' | b'f') => {}
                    Some(b'u')
                        if p.b
                            .get(p.i + 1..p.i + 5)
                            .is_some_and(|hex| hex.iter().all(u8::is_ascii_hexdigit)) =>
                    {
                        p.i += 4
                    }
                    _ => return Err(syntax()),
                }
                p.i += 1;
            }
            0..=31 => return Err(syntax()),
            _ => {}
        }
    }
    Err(syntax())
}

// Read exactly the named fields, once each, in any order. Unknown fields
// (including filenames or unsupported rendering options) cannot pass silently.
fn fields(
    p: &mut P<'_>,
    names: &[&str],
    mut read: impl FnMut(&mut P<'_>, usize) -> Result<()>,
) -> Result<()> {
    p.eat(b'{')?;
    let mut seen = 0u8;
    for n in 0..names.len() {
        if n != 0 {
            p.eat(b',')?;
        }
        let key = string(p, 16)?;
        let i = names
            .iter()
            .position(|&name| name == key)
            .ok_or_else(syntax)?;
        if seen & (1 << i) != 0 {
            return Err(syntax());
        }
        seen |= 1 << i;
        p.eat(b':')?;
        read(p, i)?;
    }
    p.eat(b'}')
}

fn number(p: &mut P<'_>) -> Result<f64> {
    p.ws();
    let start = p.i;
    let v = p
        .number()?
        .f64()
        .filter(|n| n.is_finite())
        .ok_or_else(syntax)?;
    let raw = &p.b[start..p.i];
    let digits = raw.strip_prefix(b"-").unwrap_or(raw);
    if !matches!(digits.first(), Some(b'0'..=b'9'))
        || matches!(digits, [b'0', b'0'..=b'9', ..])
        || digits
            .iter()
            .position(|&b| b == b'.')
            .is_some_and(|i| !digits.get(i + 1).is_some_and(u8::is_ascii_digit))
    {
        return Err(syntax());
    }
    Ok(v)
}

fn integer(p: &mut P<'_>) -> Result<u32> {
    p.ws();
    let start = p.i;
    let n = number(p)?;
    if !p.b[start..p.i].iter().all(u8::is_ascii_digit) || n > f64::from(u32::MAX) {
        return Err(syntax());
    }
    Ok(n as u32)
}

fn point(p: &mut P<'_>) -> Result<Point> {
    p.eat(b'[')?;
    let x = number(p)?;
    p.eat(b',')?;
    let y = number(p)?;
    p.eat(b']')?;
    Ok((x, y))
}

fn rgb(p: &mut P<'_>) -> Result<Rgb> {
    p.eat(b'[')?;
    let mut color = [0; 3];
    for (i, c) in color.iter_mut().enumerate() {
        if i != 0 {
            p.eat(b',')?;
        }
        *c = u8::try_from(integer(p)?).map_err(|_| syntax())?;
    }
    p.eat(b']')?;
    Ok(color)
}

fn array<T>(
    p: &mut P<'_>,
    max: usize,
    mut item: impl FnMut(&mut P<'_>) -> Result<T>,
) -> Result<Vec<T>> {
    p.eat(b'[')?;
    let mut values = Vec::new();
    loop {
        p.ws();
        if p.b.get(p.i) == Some(&b']') {
            p.i += 1;
            return Ok(values);
        }
        if values.len() == max {
            return Err(invalid("scene_limit"));
        }
        if !values.is_empty() {
            p.eat(b',')?;
        }
        values.try_reserve(1).map_err(|_| Error::memory_budget())?;
        values.push(item(p)?);
    }
}

enum Owned {
    Line(Vec<Point>, f64, Rgb),
    Label(Point, String, f64, Rgb),
}

impl Owned {
    fn borrow(&self) -> Primitive<'_> {
        match self {
            Self::Line(points, width, color) => Primitive::Polyline {
                points,
                width: *width,
                color: *color,
            },
            Self::Label(at, text, size, color) => Primitive::Label {
                at: *at,
                text,
                size: *size,
                color: *color,
            },
        }
    }
}

fn primitive(p: &mut P<'_>, remaining: &mut usize, text_left: &mut usize) -> Result<Owned> {
    p.eat(b'{')?;
    let tag = string(p, 16)?;
    p.eat(b':')?;
    let mut color = [0; 3];
    let mut size = 0.;
    let item = match tag.as_str() {
        "Polyline" => {
            let mut points = Vec::new();
            fields(p, &["points", "width", "color"], |p, i| {
                match i {
                    0 => points = array(p, *remaining, point)?,
                    1 => size = number(p)?,
                    _ => color = rgb(p)?,
                }
                Ok(())
            })?;
            *remaining -= points.len();
            Owned::Line(points, size, color)
        }
        "Label" => {
            let mut at = (0., 0.);
            let mut text = String::new();
            fields(p, &["at", "text", "size", "color"], |p, i| {
                match i {
                    0 => at = point(p)?,
                    1 => text = string(p, MAX_LABEL_BYTES.min(*text_left))?,
                    2 => size = number(p)?,
                    _ => color = rgb(p)?,
                }
                Ok(())
            })?;
            *text_left -= text.len();
            Owned::Label(at, text, size, color)
        }
        _ => return Err(syntax()),
    };
    p.eat(b'}')?;
    Ok(item)
}

#[derive(Default)]
struct Request {
    width: u32,
    height: u32,
    dpi: u32,
    background: Option<Rgb>,
    items: Vec<Owned>,
}

fn read(input: &str) -> Result<Request> {
    let mut p = P {
        b: input.as_bytes(),
        i: 0,
        scratch: Vec::new(),
    };
    let mut request = Request::default();
    let (mut points, mut text) = (MAX_POINTS, MAX_TEXT_BYTES);
    fields(&mut p, &["dpi", "scene"], |p, i| {
        if i == 0 {
            request.dpi = integer(p)?;
            return Ok(());
        }
        fields(
            p,
            &["width", "height", "background", "primitives"],
            |p, k| {
                match k {
                    0 => request.width = integer(p)?,
                    1 => request.height = integer(p)?,
                    2 => {
                        p.ws();
                        if p.b.get(p.i) == Some(&b'n') {
                            p.lit(b"null", Value::Null)?;
                        } else {
                            request.background = Some(rgb(p)?);
                        }
                    }
                    _ => {
                        request.items =
                            array(p, MAX_PRIMITIVES, |p| primitive(p, &mut points, &mut text))?
                    }
                }
                Ok(())
            },
        )
    })?;
    p.ws();
    if p.i != p.b.len() {
        return Err(syntax());
    }
    Ok(request)
}

/// Validate the transport limits first. The encoder validates scientific
/// geometry and physical size before reserving any output.
pub fn encode_pdf(input: &str) -> Result<Export> {
    if input.len() > MAX_INPUT_BYTES {
        return Err(invalid("input_limit"));
    }
    let Request {
        width,
        height,
        dpi,
        background,
        items,
    } = read(input).map_err(|e| {
        if e.key == "error.badIndex" {
            syntax()
        } else {
            e
        }
    })?;
    let primitives: Vec<_> = items.iter().map(Owned::borrow).collect();
    let scene = Scene {
        width,
        height,
        background,
        primitives: &primitives,
    };
    let bytes = pdf::encode(&scene, dpi).map_err(|e| match e {
        pdf::PdfError::UnsupportedText => invalid("unsupported_text"),
        pdf::PdfError::PageSize => invalid("page_size"),
        pdf::PdfError::Scene(_) => syntax(),
        pdf::PdfError::Limit => Error::memory_budget(),
    })?;
    Ok(Export {
        width,
        height,
        dpi,
        bytes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLOT: &str = r#"{"scene":{"height":360,"width":720,"background":null,"primitives":[
        {"Polyline":{"width":2,"color":[0,114,178],"points":[[40,290],[183,85],[470,315]]}},
        {"Label":{"at":[40,30],"text":"m/z 184.0733","color":[0,0,0],"size":18}}
    ]},"dpi":72}"#;

    #[test]
    fn request_matches_native_scene() {
        let items = [
            Primitive::Polyline {
                points: &[(40., 290.), (183., 85.), (470., 315.)],
                width: 2.,
                color: [0, 114, 178],
            },
            Primitive::Label {
                at: (40., 30.),
                text: "m/z 184.0733",
                size: 18.,
                color: [0; 3],
            },
        ];
        let scene = Scene {
            width: 720,
            height: 360,
            background: None,
            primitives: &items,
        };
        let expected = pdf::encode(&scene, 72).unwrap();
        assert_eq!(encode_pdf(PLOT).unwrap().bytes, expected);
        assert_eq!(
            encode_pdf(&PLOT.replace("m/z", r#"m\/\u007a"#))
                .unwrap()
                .bytes,
            expected
        );
    }

    #[test]
    fn reject_incomplete_or_ambiguous_scenes() {
        for (from, to) in [
            ("height", "width"),
            ("dpi", "unknown"),
            ("72}", "72, \"dpi\":72}"),
            ("Polyline", "Image"),
            ("114", "256"),
            ("114", "1.5"),
            ("114", "-1"),
            ("183", "1e400"),
            ("183", "0183"),
            ("183", "183."),
            ("183", "NaN"),
            ("183", "721"),
            ("width\":2", "width\":0"),
            ("m/z", r#"m\qz"#),
            ("184.0733", "µg"),
            ("72}", "0}"),
            ("72}", "72} trailing"),
        ] {
            let err = encode_pdf(&PLOT.replace(from, to)).unwrap_err();
            assert_eq!(err.key, "err.export.invalid", "{from} -> {to}");
        }
    }

    #[test]
    fn bounds_apply_across_primitives() {
        let reason = |s: &str| encode_pdf(s).unwrap_err().params[0].1.clone();
        assert_eq!(reason(&" ".repeat(MAX_INPUT_BYTES + 1)), "input_limit");
        assert_eq!(
            reason(&PLOT.replace("m/z", &"x".repeat(MAX_LABEL_BYTES))),
            "text_limit"
        );
        let line = format!(
            r#"{{"Polyline":{{"width":1,"color":[0,0,0],"points":[{}[0,0]]}}}},"#,
            "[0,0],".repeat(MAX_POINTS - 1)
        );
        let many = PLOT.replacen("\"primitives\":[", &format!("\"primitives\":[{line}"), 1);
        assert_eq!(reason(&many), "scene_limit");
    }
}
