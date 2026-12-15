//! The check of a picture before it goes into the page as it is: an allowlist of SVG elements and attributes (what `mol draw` writes), not a denylist
//! of bad words. Anything else (script, foreign content, links, styles, event attributes, comments, entities) makes the picture refused.

const ELEMENTS: [&str; 12] = [
    "svg", "title", "g", "rect", "line", "polyline", "polygon", "circle", "ellipse", "path",
    "text", "tspan",
];
const ATTRIBUTES: [&str; 37] = [
    "xmlns",
    "width",
    "height",
    "viewbox",
    "x",
    "y",
    "x1",
    "y1",
    "x2",
    "y2",
    "cx",
    "cy",
    "r",
    "rx",
    "ry",
    "dx",
    "dy",
    "points",
    "d",
    "transform",
    "fill",
    "stroke",
    "stroke-width",
    "stroke-linecap",
    "stroke-linejoin",
    "stroke-dasharray",
    "stroke-opacity",
    "fill-opacity",
    "opacity",
    "font-family",
    "font-size",
    "font-weight",
    "font-style",
    "text-anchor",
    "dominant-baseline",
    "fill-rule",
    "class",
];
const NAMESPACE: &str = "http://www.w3.org/2000/svg";

/// The text of a picture is plain: only the escapes `&amp; &lt; &gt; &quot; &#39;`.
fn plain_text(t: &str) -> bool {
    let mut rest = t;
    while let Some(i) = rest.find('&') {
        let tail = &rest[i..];
        let Some(n) = ["&amp;", "&lt;", "&gt;", "&quot;", "&#39;"]
            .iter()
            .find(|e| tail.starts_with(**e))
        else {
            return false;
        };
        rest = &rest[i + n.len()..];
    }
    true
}

/// A value: only characters of numbers, colours, font names and path data; no `&`, `<`, quote or `url(`.
fn value_ok(v: &str) -> bool {
    !v.to_ascii_lowercase().contains("url(")
        && v.chars()
            .all(|c| c.is_ascii_alphanumeric() || " .,-+#%_:/()".contains(c))
}

/// The attributes of one tag (the text after its name, up to `>` without the final `/`).
fn attributes_ok(mut a: &str, svg: bool) -> bool {
    loop {
        a = a.trim_start();
        if a.is_empty() {
            return true;
        }
        let Some(eq) = a.find('=') else { return false };
        let name = a[..eq].to_ascii_lowercase();
        if name.is_empty() || !ATTRIBUTES.contains(&name.as_str()) {
            return false;
        }
        let Some(rest) = a[eq + 1..].strip_prefix('"') else {
            return false;
        };
        let Some(end) = rest.find('"') else {
            return false;
        };
        let v = &rest[..end];
        let good = if name == "xmlns" {
            svg && v == NAMESPACE
        } else {
            value_ok(v)
        };
        if !good {
            return false;
        }
        a = &rest[end + 1..];
        // attributes are separated by a space
        if !a.is_empty() && !a.starts_with(|c: char| c.is_ascii_whitespace()) {
            return false;
        }
    }
}

/// True when `s` is one `<svg>` made only of allowed elements and attributes, balanced, with plain text.
pub(super) fn svg_ok(s: &str) -> bool {
    // The citation block that `mol draw` writes is one fixed text (no script, no link to fetch): it is taken out whole, nothing else like it passes.
    let plain = s.replacen(&mzlab_core::cite::svg_metadata(), "", 1);
    let mut stack: Vec<&str> = Vec::new();
    let mut rest = plain.trim();
    let mut closed_root = false;
    if !rest.starts_with("<svg ") {
        return false;
    }
    while !rest.is_empty() {
        let Some(lt) = rest.find('<') else {
            return false;
        };
        let (text, tag) = rest.split_at(lt);
        if (stack.is_empty() && !text.trim().is_empty()) || !plain_text(text) {
            return false;
        }
        if closed_root {
            return false;
        }
        let Some(gt) = tag.find('>') else {
            return false;
        };
        let inner = &tag[1..gt];
        rest = &tag[gt + 1..];
        if let Some(name) = inner.strip_prefix('/') {
            if stack.pop() != Some(name.trim()) {
                return false;
            }
            closed_root = stack.is_empty();
            continue;
        }
        let (inner, empty) = match inner.strip_suffix('/') {
            Some(i) => (i, true),
            None => (inner, false),
        };
        let name_end = inner
            .find(|c: char| c.is_ascii_whitespace())
            .unwrap_or(inner.len());
        let name = &inner[..name_end];
        if !ELEMENTS.contains(&name) || !attributes_ok(&inner[name_end..], name == "svg") {
            return false;
        }
        if empty {
            closed_root = stack.is_empty();
        } else {
            stack.push(name);
        }
    }
    closed_root && stack.is_empty()
}
