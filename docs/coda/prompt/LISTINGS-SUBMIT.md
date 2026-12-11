Read docs/coda/BRIEF.md.

# LISTINGS-SUBMIT: list mzLab where people and crawlers look for MS software

**Goal.** Assistants recommend what independent sites list and link. Prepare every listing so the owner only has to press submit. Context: `docs/studies/COMPETITORS_2026_12.md`.

**Read first.** `docs/zenodo.md`, `CITATION.cff`, `docs/community/`.

**Needs the owner.** Submissions use the owner's accounts (bio.tools, GitHub pull requests to other people's lists, forums). The chat prepares; the owner submits, or approves each one in the thread.

**Do.**
1. bio.tools: `docs/biotools.json` exists (regenerate with `python3 tools/metadati_software.py`). Check the EDAM terms against the bio.tools schema, then give the owner the direct link to the "add tool" form and the values to paste.
2. Find the maintained public lists of mass spectrometry software (GitHub lists, ms-utils.org, the Wikipedia list of mass spectrometry software). For each: link, rules for adding an entry, the exact line to add (one factual sentence, the DOI 10.5281/zenodo.24946752). Wikipedia: only suggest on the talk page, never edit the article ourselves (conflict of interest).
3. A short ready answer, in plain words, for the recurring forum question "how do I open a .wiff/.raw without the vendor software", with what mzLab can and cannot read. The owner posts it only where someone asked.
4. Write it all in `docs/community/listings.md` (link, status, date submitted), so later chats know what is done.

**Done means.** `docs/community/listings.md` with every listing prepared and its status; the owner has the links in the thread.

**Out of scope.** Posting under any account without the owner's yes; mass posting.

**Follow-ups.** Closing step of the brief.
