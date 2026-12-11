Read docs/coda/BRIEF.md.

# AI-FINDABLE: make mzLab easy for AI assistants and search to describe correctly

**Goal.** Assistants that search the web repeat what the first pages say. Make those pages say clearly what mzLab is, what it reads, and how it differs, with sources. Context and reasons: `docs/studies/COMPETITORS_2026_12.md` (section on AI assistants).

**Read first.** `README.md`, `docs/zenodo.md`, `docs/agenti/cli-agenti.md`.

**Do.**
1. `mzlab/web/llms.txt` (served at https://freeesta.github.io/mzlab/llms.txt): the llmstxt.org layout, a title, a two-line summary, links to the README, `docs/reader-coverage.md`, `docs/use-with-claude.md`, the CLI agent catalog, CITATION.cff. Generate it with a small tool in `tools/` from `CITATION.cff` and the README so it cannot drift; a pytest runs the tool with `--check`. Make sure the site deploy copies it.
2. README: the first paragraph says in plain sentences what mzLab reads (by vendor, linked to the coverage table) and what it does (QqQ quantitation, HRMS screening, browser + app + CLI, files stay local). Add a short "Similar projects" table built from the study (facts with links, no claims of being better). Keep public text free of AI style (owner rule; see the `scrittura-umana-anti-llm` skill if available).
3. A page in `docs/` that answers the common questions in their own words: "open a Thermo .raw without Xcalibur", "read a SCIEX .wiff without Analyst", "MRM quantitation free", "view LC-MS data in the browser". Facts and links only. The public manual is hidden by owner choice: link this page from the README, not from the hidden manual.
4. A tracking file `docs/community/ai-visibility.md`: five fixed category questions and a table (date, assistant, named mzLab yes/no, which projects it named). Fill the first row by asking the coordinator to run the questions (the cloud cannot use the assistants' apps).
5. The site and docs use `<meta name="description">` with the same one-line summary.

**Done means.** `llms.txt` served and checked by a test, README and question page merged, first tracking row written, `python3 tools/pre_pr.py` green.

**Out of scope.** Paid listings, keyword stuffing, invented reviews, any page that compares by claims without a source.

**Follow-ups.** Closing step of the brief.
