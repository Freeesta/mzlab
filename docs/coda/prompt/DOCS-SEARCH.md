Read docs/coda/BRIEF.md.

# DOCS-SEARCH: A search box over all pages, small static index, no network

**Goal.** The documentation site (`site/docs/`, built by `tools/build_manual.py`) gets a search box like other scientific software documentation: type a word, see the pages and headings that contain it.

**Read first.** `docs/agenti/manual.md`; `tools/build_manual.py` (`CSP`, `page_html`); `docs/manual/manual.css`.

**Choices.** The build writes one JSON index (page, heading id, heading text, plain text of the section); one small script file in `site/docs/` (no inline script: change `CSP` to `script-src 'self'` only) filters it in the page, with no library and no request outside the docs folder. Without JavaScript the pages work as today. Keyboard: `/` focuses the box, arrows and Enter pick a result, Esc closes.

**Measures.** Index size for the current pages (target under 150 KB), time to the first result on a slow CPU (Playwright CPU throttling 4x).

**Done means.** (1) Search finds a word on every page (test over all headings). (2) `tests/test_manual.py` covers the index and the CSP. (3) An e2e on the built docs checks keyboard use and that nothing is fetched outside `site/docs/`. (4) The axe check of the docs page is clean.

**Follow-ups.** Closing step of the brief.

**Out of scope.** Flow (mzFlow) pages while it is hidden; anything not named in the goal.
