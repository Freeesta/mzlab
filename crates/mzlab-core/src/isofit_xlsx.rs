//! An `isofit` table as an `.xlsx` workbook (`"format":"xlsx"`): the rows on a first sheet, the facts and the citation on a second one, numbers as
//! numbers and texts as inline strings, header bold. The parts are the ones `mzlab/web/xlsx.js` writes for the page's other tables, stored
//! (not compressed) by `zip::zip_stored` with a fixed date, so the site, the app and the CLI write the same bytes.

use crate::isofit_table::{Cell, Table};

const H: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";
const R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const SM: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const PR: &str = "http://schemas.openxmlformats.org/package/2006/relationships";

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The column letters of a 0-based index (A..Z, AA..).
fn col(mut i: usize) -> String {
    let mut s = Vec::new();
    loop {
        s.push(b'A' + (i % 26) as u8);
        if i < 26 {
            break;
        }
        i = i / 26 - 1;
    }
    s.reverse();
    String::from_utf8(s).unwrap_or_default()
}

#[inline(never)]
fn sheet(rows: &[Vec<Cell>], bold_first: bool) -> String {
    let mut o = [H, "<worksheet xmlns=\"", SM, "\"><sheetData>"].concat();
    for (r, row) in rows.iter().enumerate() {
        let n = (r + 1).to_string();
        o += &["<row r=\"", &n, "\">"].concat();
        let style = if bold_first && r == 0 { " s=\"1\"" } else { "" };
        for (c, cell) in row.iter().enumerate() {
            let at = [col(c), n.clone()].concat();
            match cell {
                Cell::Empty => {}
                Cell::Num(x) => {
                    let mut t = crate::json::Out::default();
                    t.num(*x);
                    o += &["<c r=\"", &at, "\"", style, "><v>", &t.0, "</v></c>"].concat();
                }
                Cell::Word(s) | Cell::Text(s) => {
                    let v = esc(s);
                    o += &[
                        "<c r=\"",
                        &at,
                        "\"",
                        style,
                        " t=\"inlineStr\"><is><t xml:space=\"preserve\">",
                        &v,
                        "</t></is></c>",
                    ]
                    .concat();
                }
            }
        }
        o += "</row>";
    }
    o + "</sheetData></worksheet>"
}

/// The workbook of `tab`: sheet `first` (the rows), sheet `Facts` (the facts, then the citation).
pub fn xlsx(tab: &Table, first: &str) -> Vec<u8> {
    let names = [first, "Facts"];
    let mut facts = tab.facts.clone();
    facts.push(vec![Cell::Text(crate::cite::text())]);
    let types = [
        H,
        "<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/xl/workbook.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml\"/><Override PartName=\"/xl/styles.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml\"/>",
        "<Override PartName=\"/xl/worksheets/sheet1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml\"/><Override PartName=\"/xl/worksheets/sheet2.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml\"/></Types>",
    ]
    .concat();
    let rels = [
        H,
        "<Relationships xmlns=\"",
        PR,
        "\"><Relationship Id=\"rId1\" Type=\"",
        R,
        "/officeDocument\" Target=\"xl/workbook.xml\"/></Relationships>",
    ]
    .concat();
    let mut book = [
        H,
        "<workbook xmlns=\"",
        SM,
        "\" xmlns:r=\"",
        R,
        "\"><sheets>",
    ]
    .concat();
    for (i, n) in names.iter().enumerate() {
        let k = (i + 1).to_string();
        book += &[
            "<sheet name=\"",
            &esc(n),
            "\" sheetId=\"",
            &k,
            "\" r:id=\"rId",
            &k,
            "\"/>",
        ]
        .concat();
    }
    book += "</sheets></workbook>";
    let mut brels = [H, "<Relationships xmlns=\"", PR, "\">"].concat();
    for k in ["1", "2"] {
        brels += &[
            "<Relationship Id=\"rId",
            k,
            "\" Type=\"",
            R,
            "/worksheet\" Target=\"worksheets/sheet",
            k,
            ".xml\"/>",
        ]
        .concat();
    }
    brels += &[
        "<Relationship Id=\"rId3\" Type=\"",
        R,
        "/styles\" Target=\"styles.xml\"/></Relationships>",
    ]
    .concat();
    let styles = [H, "<styleSheet xmlns=\"", SM, "\"><fonts count=\"2\"><font><sz val=\"11\"/><name val=\"Calibri\"/></font><font><b/><sz val=\"11\"/><name val=\"Calibri\"/></font></fonts><fills count=\"2\"><fill><patternFill patternType=\"none\"/></fill><fill><patternFill patternType=\"gray125\"/></fill></fills><borders count=\"1\"><border><left/><right/><top/><bottom/><diagonal/></border></borders><cellStyleXfs count=\"1\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\"/></cellStyleXfs><cellXfs count=\"2\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\"/><xf numFmtId=\"0\" fontId=\"1\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyFont=\"1\"/></cellXfs><cellStyles count=\"1\"><cellStyle name=\"Normal\" xfId=\"0\" builtinId=\"0\"/></cellStyles></styleSheet>"].concat();
    let s1 = sheet(&tab.rows, true);
    let s2 = sheet(&facts, false);
    let files: [(&str, &[u8]); 7] = [
        ("[Content_Types].xml", types.as_bytes()),
        ("_rels/.rels", rels.as_bytes()),
        ("xl/workbook.xml", book.as_bytes()),
        ("xl/_rels/workbook.xml.rels", brels.as_bytes()),
        ("xl/styles.xml", styles.as_bytes()),
        ("xl/worksheets/sheet1.xml", s1.as_bytes()),
        ("xl/worksheets/sheet2.xml", s2.as_bytes()),
    ];
    // seven small parts never reach the limits of the plain zip format
    crate::zip::zip_stored(&files).unwrap_or_default()
}
