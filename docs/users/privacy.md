# Privacy

- Your files never leave your computer. All the calculation happens in the browser (or in the desktop app): `.mzML` files, drawings and results are not sent to any server.
- There is no account and no visitor analytics. mzLab uses no tracking cookies or usage statistics. The page connects to its own site and to one other host, `mzlab-feedback.fedecrista.workers.dev`, only when you press «Send» in the report panel (the page's security policy allows nothing else).
- The report panel: «Send» posts the text shown under «What will be sent» (your description and the diagnostic lines you left ticked, no file and no file name) to the form host, a Cloudflare Worker. It turns the text into a public issue of the GitHub repository. The Worker reads your IP address only to limit requests to a few a minute; it writes no log and keeps nothing. «GitHub» (opens the issue form in a new tab, for you to submit) and «Copy» send nothing.
- What stays in the browser: session, drawings, progress and, for large files, a copy of the files and their indexes in the site's storage space (IndexedDB, browser file storage and page cache). It stays on this computer and this browser only. To remove it: the **"New session"** button in the header (**"Full reset"** removes everything), or the site data in your browser settings. On a shared computer, clear it at the end of the lesson.
- Who hosts the site: the site is on GitHub Pages; as with any site, GitHub may log the IP address of visitors (see [GitHub's privacy statement](https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement)). The project does not see these logs.
- Desktop app: the only connections are the update checks towards the official site and the project releases on GitHub (no data of yours is sent), and the report form host above when you press «Send»; files are read from disk and not copied elsewhere.
- Reports: in public issues, do not attach laboratory data or personal data.
- Donating a file: the «Donate this file» link, shown when a file cannot be read fully, opens a public form on GitHub. The format, size, version and error message travel in the link so the form is filled in; the file name and paths do not. Nothing is published until you submit the form yourself, and mzLab never uploads the file. See [send-files.md](send-files.md).
- Questions about privacy: open a private report at <https://github.com/Freeesta/mzlab/security/advisories/new> (as in [SECURITY.md](../../SECURITY.md)).

<!-- assistant-on: when the public assistant is switched on (proxy PHASE above "0" and its host added to the security policy), replace this comment with the section below, unchanged. tests/test_privacy_csp.py fails until then.
## The assistant (only if you turn it on)
- The assistant is off by default. Nothing is sent until you turn it on and give consent; without consent everything else works.
- What it sends: your messages, and a summary mzLab computes from your open files (instrument, acquisition, peak and parameter numbers; file names replaced by f1, f2…). Raw files never leave your computer.
- To whom: mzLab's relay on Cloudflare, which passes the request to Anthropic's Claude. Anthropic processes it under its commercial API terms and does not train on it.
- What is kept: nothing by mzLab. The relay writes no log; for its spending limits it keeps a counter on a scrambled IP (a hash with a salt that changes every day), deleted every 24 hours.
- To avoid it: do not turn the assistant on, or press «Revoke consent and turn off» in its settings.
-->
