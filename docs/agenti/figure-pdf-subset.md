# PDF font subset reproducibility

Run `python3 tools/figure_pdf_font_probe.py` with the [offline font tools and licensing notes](figure-formats.md). Run `python3 -m pytest tests/test_figure_pdf_fonts.py` for the input and validator tests. No output document or font is installed.

For each shipped WOFF2 face the probe opens the source twice. It preserves font timestamps and disables PDF identifier generation. Both the subset and the document must match byte for byte across builds. Poppler must extract the original supported text. PyMuPDF reopens the saved bytes and checks one painted line, one glyph per character with no missing glyph IDs, and a nonempty ink box within the page. These assumptions apply to the fixture strings only.

## Local results

Two processes produced identical JSON, including the full hashes. The second used `PYTHONHASHSEED=2718`. The table lists SHA-256 prefixes and ink bounds in points from the top left of a 595 × 842 pt page. The 12 pt line starts at (30, 60). The two families use different strings according to their coverage.

| Face | Subset | PDF | Left, top, right, bottom |
| --- | --- | --- | --- |
| Atkinson Hyperlegible Next Bold | `08b1c6c0f015` | `8447032b1dc6` | 29.68, 49.57, 262.41, 62.94 |
| Atkinson Hyperlegible Next Regular | `434585cecc88` | `b0c5d82bdba9` | 29.86, 49.57, 248.20, 62.94 |
| OpenDyslexic Bold | `8333fe29bfb1` | `56061d6f4f5a` | 30.84, 44.88, 571.89, 67.37 |
| OpenDyslexic Regular | `27fb19015ae0` | `3c1f25f674f6` | 30.84, 46.04, 555.54, 66.52 |

These results use fontTools 4.61.1, a local Node Brotli decoder and PyMuPDF 1.26.6. Other versions may produce different bytes. This experiment does not exercise plot collisions, shaping across languages or a Rust font subsetter.

Keep PDF opt-in. All four faces lack ₊₋⁺⁻ and Atkinson also lacks glyphs in the chemical fixture. The production Rust writer still limits text to printable ASCII with reader-provided Helvetica. Shipping embedded fonts requires a reviewed fallback, licence notices, subset naming and verification of the production implementation on all three targets.

## Optional local fallback

Run `python3 tools/figure_pdf_font_probe.py --dejavu /usr/share/fonts/truetype/dejavu/DejaVuSans.ttf` separately from the bundled-font check. It uses the same offline tools except that TTF needs no Brotli decoder. It reads an existing system font and writes only JSON. It neither downloads nor packages a font. The four bundled faces remain the default test.

This experiment accepts only the measured DejaVu Sans Book 2.37 file, SHA-256 `57f73e11f51999432bf7ab22ce55b6f945d5eca1bf824404cfa9ec2e3718c84e`. It checks installable embedding flags (fsType 0) and the exact hash of the embedded licence text (name ID 13). Review any change before updating the allowlist.

DejaVu changes are public domain. The embedded terms cover Bitstream Vera and imported Arev glyphs. They require preservation of notices and restrict modified font names containing Bitstream, Vera, Tavmjong Bah or Arev. Check both sets of terms and the final subset names and notices before any distribution. This local experiment grants no release approval.

The complete fixture includes ₊₋⁺⁻, both µ and μ, all subscript and superscript digits and both chemical and mass labels. Poppler recovered the exact text. Two runs with Python hash seeds 12 and 291 produced identical JSON. The 759,720-byte input yielded a 10,952-byte subset and a 9,820-byte PDF. Ink bounds were 30.09, 49.40, 524.07, 63.50 pt. The probe drops the FontForge timestamp table before subsetting.

The fixture fits one line of the test page. A browser may lack this font, and the Rust encoder has no Unicode fallback yet. Keep the existing opt-in policy until production coverage, layout, licensing and cross-runtime tests are complete.
