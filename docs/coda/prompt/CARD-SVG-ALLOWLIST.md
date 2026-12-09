Read docs/coda/BRIEF.md.

# CARD-SVG-ALLOWLIST: card SVG checked by an allowlist

**Goal.** `safe_svg` in `crates/mzlab-feat/src/card/decide.rs` is a denylist; the wasm card_page route puts the raw SVG into a standalone HTML with no CSP (latent: confirmed in Chrome). Use an allowlist of SVG elements and attributes (or always redraw the SVG), and add a CSP meta to the standalone page. From the site bug hunt of 7 December 2026 (re-checked on main on 9 December: still present).

**Read first.** `crates/mzlab-feat/src/card/decide.rs`, `docs/agenti/parent-card.md`.

**Done means.** tests with script, event attributes, `foreignObject` and `href=javascript:` are refused or cleaned; a normal card unchanged; parity. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
