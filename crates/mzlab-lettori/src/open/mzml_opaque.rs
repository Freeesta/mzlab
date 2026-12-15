//! The `contact` and `scanSettingsList` blocks of the header of an mzML, taken as text for `mzml_header::header_from` and written back unchanged
//! (`mzlab_core::mzmlwrite::opaque`). A block that is not well formed, is too large or points at a group the writer does not have is left out.

use super::mzml_header::tag_di;
use mzlab_core::mzmlwrite::opaque::Opaque;

/// The most bytes of one block.
const BLOCK_MAX: usize = 64 * 1024;

/// The text of every `<name …>…</name>` of `head`, in order.
fn blocks<'a>(head: &'a str, name: &str) -> Vec<&'a str> {
    let (open, close) = (format!("<{name}"), format!("</{name}>"));
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(p) = head[at..].find(&open) {
        let a = at + p;
        let after = head[a + open.len()..].chars().next();
        at = a + open.len();
        if !matches!(after, Some('>' | ' ' | '\n' | '\t' | '\r')) {
            continue;
        }
        let Some(e) = head[a..].find(&close) else {
            break;
        };
        let end = a + e + close.len();
        out.push(&head[a..end]);
        at = end;
    }
    out
}

/// True when the tags of `b` open and close in order.
fn balanced(b: &str) -> bool {
    let mut stack: Vec<String> = Vec::new();
    for t in tag_di(b) {
        match (t.closing, t.empty) {
            (true, _) => {
                if stack.pop().as_deref() != Some(t.name.as_str()) {
                    return false;
                }
            }
            (false, false) => stack.push(t.name),
            (false, true) => {}
        }
    }
    stack.is_empty()
}

/// A `sourceFileRef` names a source of the original; the writer names its own `SRC1…`, in the order of the original, so the refs follow.
fn remap(block: &str, sources: &[String]) -> Option<String> {
    let mut out = String::with_capacity(block.len());
    let mut rest = block;
    while let Some(p) = rest.find("<sourceFileRef ") {
        let end = rest[p..].find('>')? + p + 1;
        let tag = &rest[p..end];
        let id = tag.split("ref=\"").nth(1)?.split('"').next()?;
        let k = sources.iter().position(|s| s == id)?;
        out.push_str(&rest[..p]);
        out.push_str(&format!("<sourceFileRef ref=\"SRC{}\"/>", k + 1));
        rest = &rest[end..];
    }
    out.push_str(rest);
    Some(out)
}

/// The blocks of `head`; `sources` are the ids of its `sourceFile` elements.
pub(super) fn opaque_of(head: &str, sources: &[String]) -> Opaque {
    let ok =
        |b: &&str| b.len() <= BLOCK_MAX && balanced(b) && !b.contains("referenceableParamGroupRef");
    Opaque {
        contacts: blocks(head, "contact")
            .into_iter()
            .filter(ok)
            .map(str::to_string)
            .collect(),
        scan_settings: blocks(head, "scanSettingsList")
            .into_iter()
            .find(ok)
            .and_then(|b| remap(b, sources)),
    }
}
