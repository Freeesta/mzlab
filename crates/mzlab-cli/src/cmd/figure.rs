//! Export a frozen figure through the same bounded encoder as the app.
use std::fs::File;
use std::io::Read;

use mzlab_core::error::{Error, Result};
use mzlab_core::figure_scene::input::{encode_pdf, encode_svg, MAX_INPUT_BYTES};
use mzlab_core::jsonb::{text, write, Obj};

use super::Entry;
use crate::Outcome;

pub(crate) static TABLE: &[Entry] = &[Entry::new(
    "file figure",
    "mzlab-cli file figure SCENE.json --format pdf|svg --out PATH [--json]   export a vector figure",
    run,
)
.schema("figure-export/1")
.exits(&[0, 1, 2, 4, 6])];

const HELP: &str = r#"mzlab-cli file figure: export one vector scene as PDF or SVG.

usage: mzlab-cli file figure SCENE.json --format pdf|svg --out PATH [--json]

  SCENE.json  UTF-8 JSON (up to 8 MiB), with dpi and scene. Positions are canvas pixels from the top left.
  --format pdf  PDF 1.4 with printable ASCII labels. Each pixel is 72 / dpi points.
  --format svg  UTF-8 SVG in canvas pixels. DPI (1 to 65535) does not rescale the viewBox. Fonts resolve locally.
  --out PATH  replace a regular file or create one after validation. Use a different path from the scene.
  --json      print the figure-export/1 summary to stdout after saving.

Example input:
{"dpi":300,"scene":{"width":600,"height":300,"background":null,"primitives":[{"Polyline":{"points":[[12,90],[36,24]],"width":1,"color":[0,0,0]}}]}}
"#;

fn read_scene(src: &str) -> Result<String> {
    let mut bytes = Vec::new();
    File::open(src)
        .and_then(|f| f.take(MAX_INPUT_BYTES as u64 + 1).read_to_end(&mut bytes))
        .map_err(|_| Error::new("err.cli.file").with("path", src))?;
    if bytes.len() > MAX_INPUT_BYTES {
        return Err(Error::new("err.export.invalid").with("reason", "input_limit"));
    }
    String::from_utf8(bytes).map_err(|_| Error::new("err.export.invalid").with("reason", "utf8"))
}

fn run(args: Vec<String>) -> Outcome {
    let json = args.iter().any(|a| a == "--json");
    let p = match crate::extract::parse(args, &["--format", "--out"], &[]) {
        Ok(Some(p)) => p,
        Ok(None) => return Outcome::ok(HELP.as_bytes().to_vec()),
        Err(msg) => return Outcome::fail(&msg),
    };
    let [src] = p.pos.as_slice() else {
        return Outcome::fail("file figure needs one SCENE.json");
    };
    let format = match p.all("--format").as_slice() {
        ["pdf"] => "pdf",
        ["svg"] => "svg",
        _ => return Outcome::fail("file figure needs --format pdf or --format svg"),
    };
    // The global output guard checks input aliases for positional paths.
    if src.is_empty() || src.starts_with('-') {
        return Outcome::fail("use a scene path, for example ./scene.json");
    }
    let Some(out) = p
        .out()
        .filter(|v| !v.as_os_str().is_empty() && !v.to_string_lossy().starts_with("--"))
    else {
        return Outcome::fail("file figure needs --out PATH");
    };
    if p.all("--out").len() != 1 {
        return Outcome::fail("use one output path");
    }
    let encode = if format == "svg" {
        encode_svg
    } else {
        encode_pdf
    };
    let export = match read_scene(src).and_then(|s| encode(&s)) {
        Ok(export) => export,
        Err(e) => return Outcome::fail_error(&e),
    };
    if out.exists() && !out.is_file() {
        return Outcome::fail_error(
            &Error::new("err.cli.out").with("path", out.display().to_string()),
        );
    }
    let len = export.bytes.len();
    let mut result = crate::emit(export.bytes, &Some(out));
    if json && result.code == 0 {
        let doc = Obj::new()
            .put("schema", text("figure-export/1"))
            .put("format", text(format))
            .i("width", i64::from(export.width))
            .i("height", i64::from(export.height))
            .i("dpi", i64::from(export.dpi))
            .i("bytes", len as i64)
            .done();
        result.stdout = (write(&doc) + "\n").into_bytes();
    }
    result
}

#[test]
fn figure_pdf_keeps_the_summary_separate_and_rejects_bad_input_before_writing() {
    use crate::contract_tests::{one_error, run};
    let dir = tempfile::tempdir().unwrap();
    let scene = dir.path().join("scene.json");
    let pdf = dir.path().join("plot.pdf");
    let input = scene.to_str().unwrap();
    let output = pdf.to_str().unwrap();
    let export = |format: &str, path: &str| {
        run(&[
            "file", "figure", input, "--format", format, "--out", path, "--json",
        ])
    };
    let request = r#"{"dpi":300,"scene":{"width":600,"height":300,"background":null,"primitives":[{"Polyline":{"points":[[12,90],[36,24]],"width":1,"color":[0,0,0]}}]}}"#;
    std::fs::write(&scene, request).unwrap();
    one_error(&export("pdf", input), 2, "overwrite input");
    one_error(&export("png", output), 2, "unsupported format");
    one_error(&export("pdf", dir.path().to_str().unwrap()), 6, "directory");
    assert!(!pdf.exists());
    let svg = dir.path().join("plot.svg");
    let saved = export("svg", svg.to_str().unwrap());
    assert_eq!(saved.code, 0, "{}", saved.stderr);
    let summary: serde_json::Value = serde_json::from_slice(&saved.stdout).unwrap();
    let xml = std::fs::read_to_string(svg).unwrap();
    assert!(xml.starts_with("<svg ") && xml.contains("<polyline "));
    assert_eq!(summary["format"], "svg");
    assert_eq!(summary["bytes"], xml.len());
    let ok = export("pdf", output);
    assert_eq!(ok.code, 0, "{}", ok.stderr);
    let bytes = std::fs::read(&pdf).unwrap();
    assert!(bytes.starts_with(b"%PDF-1.4"));
    assert_eq!(
        bytes,
        mzlab_core::figure_scene::input::encode_pdf(request)
            .unwrap()
            .bytes
    );
    assert!(ok.stdout.ends_with(b"\n"));
    let summary: serde_json::Value = serde_json::from_slice(&ok.stdout).unwrap();
    assert_eq!(
        summary,
        serde_json::json!({
            "schema":"figure-export/1", "format":"pdf", "width":600,
            "height":300, "dpi":300, "bytes":bytes.len()
        })
    );
    for bad in [b"{}".as_slice(), &[0xff]] {
        std::fs::write(&scene, bad).unwrap();
        let err = one_error(&export("pdf", output), 1, "bad scene");
        assert_eq!(err["error_key"], "err.export.invalid");
        assert_eq!(std::fs::read(&pdf).unwrap(), bytes);
    }
    std::fs::File::create(&scene)
        .unwrap()
        .set_len(mzlab_core::figure_scene::input::MAX_INPUT_BYTES as u64 + 1)
        .unwrap();
    one_error(&export("pdf", output), 1, "oversized scene");
    assert_eq!(std::fs::read(&pdf).unwrap(), bytes);
}
