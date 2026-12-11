Read docs/coda/BRIEF.md.

# APP-RECENT-DOCK-JUMP: recent files in the macOS Dock menu and Windows jump list

**Goal.** The recent files also appear in the macOS Dock menu and the Windows jump list: in `note` call `NSDocumentController.noteNewRecentDocumentURL` (macOS, `objc2`) and `SHAddToRecentDocs` (Windows, `windows` crate, one feature); clear on "Clear recent". Measure the app size before and after and state it.

**Read first.** `docs/agenti/rust-desktop-recent.md`, `crates/mzlab-desktop/src/recent_cmd.rs` (`note`), `menu.rs`.

**Done means.** Hand-check lines for macOS and Windows in the PR body; `python3 tools/pre_pr.py` green.

**Out of scope.** The site; Linux.

**Follow-ups.** Closing step of the brief.
