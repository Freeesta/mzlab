# App: following the system's accessibility settings

Desktop app only (APP-A11Y-OS-FOLLOW, list #4790). The page side is in `mzlab/web/settings.js` (`a11yHighContrast`, `a11yApply`), the window buttons in
`crates/mzlab-desktop/shim/desktop-shim.js` and `desktop-titlebar.css`, the checks in `crates/mzlab-desktop/tests/e2e_shim_a11y.py` (Chromium with emulated media).

## What each webview reports

Written from the engines' documentation. «untried» = no machine of that system was used; Chromium emulation proves the page code, not the report of the webview.

| System setting | macOS (WKWebView) | Windows (WebView2) | Linux (WebKitGTK) |
|---|---|---|---|
| Increase contrast / contrast themes | `prefers-contrast: more` from «Increase contrast» (untried) | `forced-colors: active` and `prefers-contrast: more` from a contrast theme (untried) | not reported in the versions we know of (untried) |
| Reduce motion / animations off | `prefers-reduced-motion: reduce` (untried) | `prefers-reduced-motion: reduce` when «Show animations» is off (untried) | follows the GTK animations setting in recent versions (untried) |
| Larger text | not followed: macOS has no system text scale for web content (untried) | text size setting may scale the webview; not confirmed (untried) | not followed (untried) |

Where a report is missing the app's own settings still work: contrast switch and text size in Settings.

## What the app does

- **Contrast.** The app's switch has three states: untouched, on, off. Untouched follows `prefers-contrast: more` and `forced-colors: active`, live. A switch turned on or off by the user wins. «Reset» goes back to untouched. The Settings row says so.
- **Motion.** `data-a11y-reduce` follows `prefers-reduced-motion` live (no switch of its own).
- **Window buttons (Windows, Linux).** Names come from the `win.*` lang keys. They are the last controls of the header in Tab order, with a 2 px focus ring, a border in forced colours and Highlight colours on hover and focus.
- **Text.** At 200 % text and half a screen the window buttons stay inside the window (checked in Chromium).

## Not done

- A check with the real webviews on macOS and Windows (listed in APP-REAL-WINDOW-CHECKS).
- A screen-reader pass of the window buttons (Narrator, VoiceOver, Orca).
- The report of the Linux webview for contrast and motion.
