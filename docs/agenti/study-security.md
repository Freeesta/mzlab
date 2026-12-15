# Security study of mzLab

Scope: what an attacker gains by handing the user a crafted file (data file, folder, Flow plan) or by controlling the published site content. Every item has a severity, the place in the code, how it was checked and a one-sentence fix. CONFIRMED means reproduced by running the code (command given) or read directly in a configuration file; SUSPECTED means traced by reading only, or bounded by a mitigation.

## Coverage

| Area | State | What was done |
|---|---|---|
| Rust readers | partial | `unsafe` inventory (whole workspace); the mutation test of the readers at 20 times its rounds; a wider mutation harness on Agilent `.D`, ANDI `.cdf` (every byte offset) and part of Bruker PASEF |
| Desktop app | reviewed by reading | the 24 Tauri commands, capabilities, `mzlab://` serving, updater, downloads, assistant; two items run (C1, C2) |
| Browser front end | partial | CSP of `index.html` and `tauri.conf.json`, `message` handlers, a sample of the HTML sinks, the caching rules of `sw.js` |
| Supply chain | partial | the 17 workflows (pins, triggers, permissions, expressions, installs), `deny.toml`, Dependabot; no advisory database run |

Not done: the wider harness on `.wiff`, Thermo, Waters, Shimadzu, Bruker TDF/TSF, mzML, mzXML, gzip, the libraries (MSP, MGF, MassBank, JSON), drawing files and `.mzidx`; a full triage of the 375 HTML sinks of `mzlab/web/*.js`; OPFS names built from file names; the registration and update flow of the service worker; `cargo audit` / `cargo deny check advisories` (no tool run in the study; the daily job `advisories.yml` is the standing check); versions of the vendored JavaScript (`mzlab/web/vendor/`).

## CONFIRMED

### C1 - medium - the decision write of `feat/attributio/review` lands in a window-named folder
- Where: `crates/mzlab-desktop/src/feat_attributio.rs:37` and `write_in` (`:113-178`), dispatched at `crates/mzlab-desktop/src/feat.rs:420`.
- What: the route writes the decisions file under `folder` taken from the request. The write is held to a plain, non-hidden `.csv` path (no absolute path, `..`, drive, `:`, backslash, dot file or other extension); Windows device names `CON`/`PRN`/`AUX`/`NUL`/`COMn`/`LPTn` are refused; every existing ancestor must canonicalize inside `folder` and a symlink at the destination is refused. A window script cannot drop a dot file or a file of an extension of its choice, so the shell-start-up-file path to code execution is closed.
- Residual: `folder` is still an absolute path from the request, not a native dialog, so a window script still picks which existing directory receives a `.csv` whose free-text cells (`justification`, `decided_by`) it controls, overwriting a `.csv` already there; the containment check runs before `create_dir_all`/`std::fs::write`, a check-then-write race if a parent is swapped for a link in between; the device rule omits `CONIN$`, `CONOUT$` and names with a trailing space or dot.
- Reach: needs script in the window (an HTML injection that passes the CSP, or a hostile web part delivered by the update, see S3). No page code sends `folder`.
- Fix: take the folder from a native dialog kept on the native side, open the destination once under it (resolve then write through the same handle), and extend the device-name rule.

### C4 - low - Python packages without a version on the path of the installers
- Where: `.github/workflows/desktop.yml:49-50` (`pip install numpy`, `pip install playwright`), called by `release.yml:294`; the same pattern in the test workflows.
- What: a compromised release of one of those packages runs in the job that builds the installers. The job has `contents: read` only and the draft is made by a separate job behind the `release` environment, which limits the damage to the built files.
- Fix: install from a file with pinned versions and hashes (`pip install --require-hashes -r ...`) in the jobs whose output is published.
- Done (11 Dec 2026): `tools/requirements-ci.txt` (hashed, from `requirements-ci.in`, Dependabot `/tools`) in every job of `release.yml` and the workflows it calls; `tools/controlla_pip.py` (test `tests/test_controlla_pip.py`) fails on any other `pip install` there.

### C5 - low - `cargo-cyclonedx` installed without a version
- Where: `.github/workflows/sbom.yml:20` (`cargo install cargo-cyclonedx --locked`), called by `release.yml:299`; every other `cargo install` of the workflows names a version.
- Fix: add `--version X.Y.Z`.

### C6 - low - the installers are not signed
- Where: `.github/workflows/desktop.yml:2` states it; `release.yml` publishes `SHA256SUMS` in the same release as the files.
- What: the sums prove integrity against a damaged download, not origin: whoever can replace a file of the release can replace the sums.
- Fix: sign the installers (or at least `SHA256SUMS`, with a key kept in the `release` environment) and say in the release notes how to verify.

## Guards in place (read in the code)

These two routes carry a guard against a write outside the run folder and a panic on a crafted value; the guard is the behaviour in the code, and each was reproduced without the guard to confirm the path is real.

### C2 - the `id` of a Flow step cannot leave the run folder
- Where: `crates/mzlab-core/src/flow/parse.rs:38` (`instance_id_ok`), applied by the plan parser and mirrored by the JS pre-check; sinks `r.work.join(format!("{}.json", job.instance.id))` at `crates/mzlab-cli/src/flow.rs:269` and siblings.
- State: an instance id, and a compare variant label in `<id>~<label>`, accept only `[A-Za-z0-9_.-]`, no leading dot, at most 128 bytes, so the `<id>.ext` file always stays in the run folder; every route (CLI, app Flow page, site) parses through `mzlab-core::flow`. An absolute or `../` id is refused with `err.flow.instance.id`, not run.

### C3 - an Agilent `.D` with `AcquiredTime` cut inside a character does not panic
- Where: `crates/mzlab-core/src/agilent_ext/mod.rs:284` and the twin `crates/mzlab-core/src/agilent/mod.rs`: the head of `Contents/AcquiredTime` is taken with `t.get(..19)`.
- State: a value whose byte 19 falls inside a multi-byte character makes `get` return `None`, so the time is read as absent (as for a short value) instead of a `split_at` panic that would abort the app and the CLI (`panic = "abort"`) and trap the `.wasm`.

## SUSPECTED

| # | Severity | Where | What | Fix |
|---|---|---|---|---|
| S1 | fixed | `crates/mzlab-desktop/src/dropped.rs`, `pick.rs` (`register_paths`) | was: the command registered any path the page gave. Now the native drop event (`WindowEvent::DragDrop`) notes its paths and `register_paths` takes only those, once (unit tests in `dropped.rs`; the window e2e checks a path never dropped is refused) | done (SEC-APP-ORIGIN) |
| S2 | fixed | `crates/mzlab-desktop/src/links.rs` (`allow_origin`), `main.rs` (`serve`) | was: every `mzlab://` answer carried `Access-Control-Allow-Origin: *`. Now a request from a foreign or `null` origin gets a 403 before the route runs, and the answer names the app origin; the navigation rule is `links::decide` (PR 4442) | done (SEC-APP-ORIGIN) |
| S3 | medium | `crates/mzlab-desktop/src/update.rs:28-30`, `:328-366` | the updater of the web part trusts TLS only: the manifest and its SHA-256 list come from the same host as the payload, with no signature; a compromised Pages deploy or repo write ships a web part that reaches C1 and S1. `update_apply` (`main.rs:246`) is also a plain command any window script can call | sign the manifest with a key embedded in the binary and verify it before apply |
| S4 | low | `crates/mzlab-desktop/src/store.rs:273-278`, `idxbuild.rs:201-211` | these refuse `/ \ NUL . ..` in a stored name but not `:`; on Windows `lr/upload?name=C:x` (`rpc.rs:46-66`) becomes a drive-relative path or an NTFS alternate stream. `libraries.rs:335-348` already refuses `:` | refuse `:` in the name, as `libraries.rs` does |
| S5 | low | `crates/mzlab-core/src/agilent_ext/datams.rs:166`, `:265-266` | `MSScan.bin` / `MSPeak.bin` declare the scan and peak counts; a crafted header makes the Agilent reader spike to a single ~63 MB allocation in the mutation harness. It stays under the site budget (192 MB) and the desktop budget (1024 MB), so it is a spike, not an out-of-memory, but the count drives the size before any point is read | check the declared counts against `Limits` (as the other readers do) before reserving |
| S6 | fixed | `crates/mzlab-llm/src/provider/pin.rs`, `crates/mzlab-desktop/src/llm.rs` | was: a request built by the page went out with its own path and headers. Now its URL must be an endpoint of the provider and URL, headers and key slot are rebuilt from the provider; only the body is the page's | done (SEC-APP-ORIGIN) |

## Clean areas (checked, nothing found)

- `unsafe`: only two sites in the workspace outside tests. `crates/mzlab-desktop/src/mapped.rs:21` (read-only mmap; truncation under the map is a crash at worst, documented) and `crates/mzlab-lettori-wasm/src/reading.rs:435` (memory views read before any other call, documented). No `unsafe` in `vendor/opentfraw`.
- The mutation test of the readers (`crates/mzlab-lettori/tests/reader_mutations.rs`) at `MZLAB_MUTAZIONI=20` (mzML numpress, mzXML, gzip single and multi-member, ANDI, Shimadzu `.qgd`/`.lcd`, Thermo TSQ, Waters, Bruker TDF): no panic, no hang, no non-finite number passed on.
- The wider harness over every byte offset of the ANDI `.cdf` seeds and part of Bruker PASEF (`.tdf_bin`): no panic, no hang, no allocation over budget. The declared-count limits of `crates/mzlab-core/src/readers.rs:48-98` (`Limits::sito/desktop`, `ok_entries`, `profondita_ok`) are applied by the readers before allocating or recursing.
- Recursion bounds: `crates/mzlab-core/src/json.rs:102` (depth 64), `crates/mzlab-core/src/xmltree.rs:181` (depth 256).
- CSP of the site (`mzlab/web/index.html`) and the app (`crates/mzlab-desktop/tauri.conf.json`): `default-src 'self'`, `object-src 'none'`, `base-uri 'none'`, `form-action 'self'`, no `unsafe-inline`/`unsafe-eval` and no `blob:` for scripts (hashes plus `wasm-unsafe-eval`; the mzFinder modules once imported from `blob:` URLs load from `static/mzfinder/`); `connect-src 'self'` on the site. An injected inline handler or inline `<script>` is blocked.
- CSP gaps left: `style-src 'unsafe-inline'` (about 40 `style=` in `index.html`, 380 in the scripts, and Ketcher's React styles: too many to move to classes), and the Draw frame's own policy (`update_serve.rs` `FRAME_CSP`, Ketcher needs `unsafe-eval` and `blob:`).
- Service worker (`mzlab/web/sw.js`): every cached file is SHA-256 checked against a manifest the page delivers before it is served (`:103`, `:124`, `:241`, `:280`); only status-200 responses are cached (`:162`, `:302`); `skipWaiting` fires only on the page's own `sw-attiva` message (`:216`). The `message` listener acts on that one op alone.
- `BroadcastChannel("mzlab")` (`mzlab/web/archivio.js:21-24`) and the window `message` listeners (`draw.js:26`, `first-paint.js:47`) check `e.source`/`e.data.type`; the channel is same-origin, so another origin cannot post to it.
- Desktop: no process spawn, no OS-shell open, no opener, no native-library load on the app path; no `eval`/`execute_script`; `emit("mzlab-open", ())` carries no payload. Argv, single-instance and file-association opening (`open.rs`, `opening.rs`) filter options and take the extension from the readers registry. `folder::resolve` and `libraries::Folder::resolve` keep plain components only. `update_serve.rs` normalises paths and refuses symlinks and native files with a canonical `starts_with`.
- Downloads (`download.rs`, `download_sources.rs`) use an exact host allow-list, https only, re-check each redirect and verify a per-piece and whole SHA-256. The assistant key (`llm.rs`) is stored `0600` by temp+rename and never returned to the page (`has_key` only).
- Supply chain: every third-party `uses:` in `.github/workflows/` is pinned to a full commit SHA; the only tag references are the repo's own reusable workflows (`release.yml` → `desktop.yml`, `sbom.yml`), which is safe. Every workflow has a top-level `permissions:`; write grants are scoped to the job that needs them (`codeql` security-events, `pages` id-token, `metriche`/`stat-ci`/`release` contents). No `${{ github.event.* }}` or `head_ref` is interpolated into a `run:` shell; event values reach steps through `env:`.
- `metriche.yml` (a `workflow_run`) checks `head_repository.full_name == github.repository` before running. `deny.toml` denies unknown registries and git sources; it ignores no advisory (a vulnerability is fixed by a lockfile bump).

## Second check, 9 December 2026

Scope: updates, the no-account report form, hostile files, dependencies. Read in the code unless said; nothing was exploited.
- Updates, Tauri installer: signed (minisign), `requireSignedVersion` blocks replaying an old signed file; the public key is added by `desktop.yml`, so a binary built without the key registers no updater. Web part: every file name goes through `safe_rel`, size and SHA-256 are checked, a response is capped one byte over the declared size, a failed trial returns to the previous version. Gap: the manifest itself is unsigned (S3, row SEC-WEB-MANIFEST-SIGN).
- Report form (PR 4438): the text sent is the user's own description plus anonymised counts, shown before the press.
- The report Worker is in `tools/feedback-worker/` (SEC-FEEDBACK-WORKER; `tests/test_feedback_worker.py`): content type and size before parsing, 5 requests a minute per IP (`RATE` binding; none = all refused), control characters out, `@name`, `#N` and `http(s)://` broken by a zero-width space, GitHub's error text never echoed. Deploying it is the owner's step (`wrangler deploy`, secret `GITHUB_TOKEN`). The `workers.dev` host name carries the owner's name. The assistant proxy has per-session, per-IP, daily and monthly spend caps (`assistant-proxy.md`); `proxy/` has no npm dependency.
- Hostile files: the mutation test of the readers ran at `MZLAB_MUTAZIONI=10` (see the PR body for the result); the weekly `fuzz.yml` covers 15 targets. Two bounds missing: SEC-INPUT-BOUNDS (S5, upload `total`). `register_paths` takes only dropped paths since SEC-APP-ORIGIN (S1).
- Dependencies: `cargo deny check advisories` could not run in the cloud container (the RustSec database host is blocked); the daily `advisories.yml` is the check. `proxy/` and `proxy/test/` have no dependencies, so `npm audit` has nothing to audit.
- Fixed in this check: a `:` in a stored file name is refused on Windows (S4); `cargo-cyclonedx` is pinned (C5). Still open: C6, the `blob:` in `script-src` (SEC-CSP-BLOB).

## How to regenerate the malformed inputs (none committed)

- C3 (guard check): `python3 tools/agilent_sintetico.py OUT synt.D 12`, then edit `OUT/synt.D/AcqData/Contents.xml` so `AcquiredTime` has a multi-byte character at byte 19 (e.g. `2025-05-15T16:00:4é`); `mzlab-cli file convert OUT/synt.D --out X` finishes with the time read as absent, no abort.
- C2 (guard check): a folder with a one-record `lib.msp`, a one-spectrum `q.mgf` and a `plan.json` with an absolute-path or `../` step `id`; `mzlab-cli flow run plan.json --out run` and `flow check` both refuse it with `err.flow.instance.id`.
- C1 residual: an engine-level test in `crates/mzlab-desktop/tests/` built like `feat_attributio.rs`, `kind:"decision"` with `folder` set to an absolute existing temp folder and `path` a plain `x.csv`, writes `x.csv` there with the content-controlled cells; a dot file or non-`.csv` `path` is refused. S1/S2/S3 need the window build (`--features app`) and were read in the code, not run.
- Readers: the mutation harness is `MZLAB_MUTAZIONI=N cargo test -p mzlab-lettori --features tutte --test reader_mutations`; the seeds come from the test builders in `crates/mzlab-lettori/tests/common*` and from `tools/*_sintetico.py` and `tools/wiff_riferimento.py`.
## Third check, 14 December 2026

Scope: abuse of the no-account report and suggestion form, the voluntary error report, the state of the 9 December rows, dependencies, the agents. Open items that would help an attacker before they are fixed are tracked in the private data repository, not here.
- Report Worker (`tools/feedback-worker/`): a per-IP limit alone does not stop a flood from many addresses, and an IPv6 sender holds a whole /64. Now: the IPv6 key is the /64; 3 a minute per key; 10 a minute for all senders (`RATE_ALL`); at most `DAILY_MAX` (30) issues per UTC day whatever the senders (`DailyCap`, one SQLite Durable Object, free plan); a missing binding refuses every request.
- A full day answers 429 and the panel's GitHub link still works. The desktop app origins are accepted (they were refused, so «Send» failed in the app). The rate binding moved from `[[unsafe.bindings]]` to the GA `[[ratelimits]]`. Deploy: the manual workflow `feedback-worker.yml` (tests first, `wrangler@4.173.1` pinned, `main` only, environment `cloudflare`).
- Still open on the form: the issues are created with the owner's personal token, so a flood that passes the caps lands on the owner's account; a GitHub App or a bot account with Issues: write on this repo only would carry it instead. A challenge (Turnstile) would stop scripts but adds a third-party script to a site that loads none; not proposed.
- Error report (`errore-rapporto.js`): after a successful send the button stays off, so one report cannot become two issues. The text is shown before the press; file names are cut by `FILE_LIKE`, but folder names before a space in an error message can remain (the user sees them first).
- Issue text from the form reaches agents: `docs/agenti/triage.md` already treats it as untrusted data (read, never run, never copied). Keep it so.
- Dependencies: `cargo audit` with the RustSec database of this date (cloned from GitHub, as the RustSec host is blocked in the cloud): no vulnerability. Unsound or yanked, fixed by a lockfile bump here: `tokio` 1.54.2 (RUSTSEC-2026-0386), `rustix` 1.1.6 (RUSTSEC-2026-0486), `pin-project-lite` 0.2.19 and `async-executor` 1.14.1 (yanked).
- Left: `glib` 0.18 (RUSTSEC-2024-0429, unsound, comes with the GTK 3 stack of Tauri) and unmaintained transitive crates (`chrono`, `proc-macro-error`, `zvariant*`, `zbus_names`); none has a fixed release in reach. The vendored JavaScript (`mzlab/web/vendor/`: Ketcher 3.18.0, OpenChemLib 9.25.1) is outside Dependabot.
- Rows of 9 December: S1, S2, S6 and the `blob:` of `script-src` done (PR 4813); S4, S5, C4, C5 done; S3 (signed web-part manifest) waits for the owner's key choice; C6 (unsigned installers) waits for a signing route; C1 residual open.
- New, suspected: the Draw frame (`#kframe`) is same-origin with `allow-scripts allow-same-origin`, so its `unsafe-eval` policy does not isolate it from the window; a script injected through a drawing file opened in Ketcher would run with the window's rights (the IPC of the app included). Fix: serve the editor from its own origin and talk through `postMessage` only.
- Checked, nothing new: XML readers do not expand DTD entities (`xmltree.rs` skips the DOCTYPE, `quick_xml` resolves only the predefined ones); the zip reader caps the inflated total (`zipread::plan`); gzip streams in 64 KiB steps under a 4 GB cap; a sample of the `innerHTML` sinks with file names, labels and titles goes through `h` or `EH`; the MCP server keeps every path inside its root (`cmd/mcp`, PR 4307); no `pull_request_target`, and event values reach `run:` through `env:` only.
- CSV formulas (#4920): a text cell that starts with `= + - @`, tab or CR runs as a formula in Excel or LibreOffice. `mzlab_core::csv_safe::text_cell` puts a `'` before such a cell and `strip_guard` removes it on read, so names round-trip; numbers never pass through it. All CSV writers (Rust and `xlsx.js`) use it; `safe_cell` leaves plain numbers and a lone `+`/`-` alone, `lists::csv::split` strips the `'`. `tests/test_csv_writers_guard.py` fails on a new writer (`hypo/biot.rs`, a tool input, is exempt).

## Draw frame hardening, 15 December 2026 (SEC-DRAW-FRAME-ORIGIN, issue #4860)

- Before: only the desktop app gave the editor frame a policy (`FRAME_CSP`, `update_serve.rs`). On the site the frame's document had none, so a script injected through a stranger's drawing file could be inline, load from any host and send data out.
- Now: `mzlab/web/vendor/ketcher/index.html` carries the same policy as a meta tag (no inline script, no remote host, no `object`, no `base`). `tests/test_ketcher_frame_csp.py` keeps the two copies equal.
- Still open: the frame is not isolated from the window. `window.parent` stays reachable because the frame is same-origin, so the acceptance of #4860 (`window.parent.document` throws) needs the rewrite of Draw described in the issue (about 20 modules call the live `ketcher` object; PR 4931 is its first step). That rewrite is a product and risk decision left open.
