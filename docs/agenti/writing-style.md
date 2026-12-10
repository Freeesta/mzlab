# Writing public text without the marks of AI prose

For every user-facing text: docs/manual pages, site strings, README, release notes, PR bodies. Source: Wikipedia "Signs of AI writing" (WikiProject AI Cleanup, read 10 Dec 2026). The list describes patterns, not rules; one hit proves nothing, density does. Re-read the page before a large text: it changes with the models.

## Content
- Puffed-up significance: "stands/serves as", "a testament", "plays a pivotal/crucial/key role", "underscores/highlights its importance", "reflects broader", "evolving landscape", "marks a shift", "setting the stage for". Say what the thing does, with a number.
- "Has shaped discussions about X, Y and Z": drop it.
- Notability by listing outlets ("covered by independent media") and identification by a source ("is listed in"): give the source once or nothing.
- Online presence, "strong digital presence": no.
- Superficial -ing tails: ", highlighting…", ", ensuring…", ", reflecting…", ", fostering…", ", contributing to…", "valuable insights", "align/resonate with". Cut the tail or put a fact in its place.
- Vague connection: "in connection with", "associated with", "in association with". Say the relation.
- Vague attribution: "experts argue", "industry reports", "several sources". Name the source or delete.
- Outline conclusions: "Despite these challenges…", "Future outlook". End on the concrete consequence.
- Hedging about sources ("based on available information", "specific details are limited"): state what is known and what was checked.

## Words
Additionally (opening a sentence), align with, boasts (for "has"), bolstered, crucial, deep dive, delve, emphasizing, enduring, enhance, fostering, garner, highlight (verb), interplay, intricate, landscape (abstract), meticulous, pivotal, robust, showcase, tapestry, testament, underscore (verb), valuable, vibrant.
- Copula avoided: "serves as / features / offers / represents / refers to" where "is / has" is meant. Write is and has.
- Negative parallelism: "not just X, but Y", "not X, but Y", "Y rather than X" when nobody said X.
- Rule of three: three adjectives, three phrases, three items. List as many as there are.

## Form
- Title Case in headings (use sentence case); bold in running text; lists of "**Label**: sentence"; emoji in headings or lists; curly quotes; Markdown that the target does not render; wrong heading levels.
- Em dashes as an effect: use a comma, a colon, brackets or a full stop.

## Leftovers to never ship
"I hope this helps", "Certainly!", "Would you like…", "here is a…", placeholders ("[date]", "[URL]"), invented DOIs or links, links to searches.

## Check
`python3 tools/controlla.py` does not cover this. Before a push of text, grep the changed files for the words above and the em dash, and read three paragraphs aloud: sentence lengths should differ, no repeated openings. One concept keeps one term.
