# Faster site opening: roadmap of the five levers, with measurements

Site only (the desktop app serves `mzlab://` locally: no network, no service worker). Five levers were named for a faster opening: a smaller engine `.wasm`, a persistent browser cache, smaller CSS, fonts and icons, shorter internal names, fewer separate files. This file says what each one is worth here, measured, and what follows. Abandoned routes also have their row in `optimizations-tried.md`.

## How it is measured
- `python3 tests_e2e/misura_h2.py A=DIR_A,B=DIR_B --rtt 0,40 --runs 5`: built sites side by side, each behind its own local HTTP/2 mirror (`tests_e2e/h2_mirror.mjs`: gzip, ETag, `max-age=600` like GitHub Pages; `--rtt` waits before every answer, `--kbps` is one shared link). HTTP/2 because the HTTP/1.1 mirror of `misura_ricarica.py` queues the ~250 files of a first visit on 6 connections (it shows the same first visit at 2.0 s instead of 0.9 s).
- `cold` = first visit, timed on the page after the isolation reload; `warm` = reload once the service worker has filled its cache. `ready` = `qqReady` (engine started), ms from the navigation start, median [min-max] of 5 interleaved runs, a new Chromium per run, 4 vCPU cloud machine. Measures, never asserts.
- Site under test: `tools/prepara_sito.py`, served scripts shrunk (`tools/js_min.py`), engine through `tools/wasm_opt.sh ... @motore` as in `pages.yml`.

## Where the opening stands
| Scenario | RTT 0 ms | RTT 40 ms | RTT 40 ms, 20 Mbit/s link |
|---|---|---|---|
| first visit, ready | 888 [757-963] | 1047 [998-1173] | 1513 [1454-1573] |
| first visit, first paint | 179 | 264 | 326 |
| repeat visit, ready | 446 [426-463] | 452 [431-520] | no network needed after the page |
| repeat visit, first paint | 98 | 135 | - |

- Before `ready` the page asks for 250 files: 243 scripts (2,163 KB served, the 150 files of the start-up list `L` of `carica.js` are 1,192 KB, gzip 459 KB), the engine `.wasm` (2,542 KB, gzip 1,093 KB), 4 style sheets (164 KB, gzip 40 KB), one SVG and one PNG. No font and no other image is on the path.
- The interface is painted long before `ready`; `ready` is the engine worker (`measurements-loading.md`, «Boot order»). On a real link the first visit is bound by the engine download: 1,093 KB of gzip are 0.44 s at 20 Mbit/s.

## 1. Smaller engine `.wasm`: nothing left in the build flags
- The published engine has no `name` and no `producers` section (`wasm-opt` drops them): sections after `wasm_opt.sh` are code 2,402,959 B, data 126,584 B, `target_features` 157 B, the rest under 12 KB together. There is no debug text to strip.
- `wasm-opt` variants on the same engine (bytes / gzip -9): `-O3` 2,541,616 / 1,093,094 (the build); `-Oz` 2,525,235 / 1,092,050; `-Os` 2,532,621 / 1,092,363; `--converge` 2,541,259 / 1,092,050; `--generate-global-effects` 2,541,476 / 1,092,929; `--gufa-optimizing` 2,541,777 / 1,093,193; a second `-O3` 2,541,373 / 1,092,428; `-O4` 2,544,610 / 1,096,020; `--strip-target-features` -160 B.
- So no flag moves the download by more than 0.1 % (the gzip is what travels), and `-O3` stays for its speed (`wasm-caps.md`). A new byte layout would also make every visitor download all the modules again, for nothing.
- Only less code makes it smaller. Engine code by crate (name section before `wasm-opt`, 2.6 MB of code): `mzlab-core` 68.5 %, `core` + `alloc` + `std` 15 %, `zlib-rs` 2.5 %, `mzlab-picchi` 2.4 %, the `wasm-bindgen` bridge 3.4 %. Inside `mzlab-core` the vendor readers the engine opens by itself weigh about 0.41 MB (16 % of the code): `agilent` 148 KB, `wiff` 127 KB, `methodinfo` 65 KB, `method_wiff` 21 KB, `methodview` 20 KB, `chromeleon` 17 KB, `ole` 15 KB.
- Next step (queue row ENGINE-READERS-STUDY): study moving the `.wiff` and Agilent `.D` readers of the engine behind the reader modules, as a `.raw` already is (`external.rs`, `readers-module.md`). Expected: an engine about 15 % smaller for everybody, one more module download at the first `.wiff` or `.D`. A product choice, so the owner decides after the study.

## 2. Persistent browser cache: in place
- `sw.js` keeps every app file by SHA-256 (`service-worker.md`): a repeat visit downloads the page and the manifest only, an update only the changed files (52 KB and 6 files instead of 8.9 MB, `measurements-speed-site.md`).
- One step is left and it is a behaviour the visitor sees: serving the page itself from the cache (`?nav=cache`, built and tested, off by default). Measured in `measurements-navigation.md`: repeat visit at RTT 40 ms first paint 133 → 92 ms and ready 454 → 396 ms; at RTT 150 ms 239 → 101 ms and 503 → 376 ms; offline the page opens at once instead of after the 3 s wait. The price: a new version shows one load later, with the "New version ready" line. Queue row NAV-CACHE-DEFAULT, owner decision.

## 3. CSS, fonts, icons
- **CSS: done.** The build drops the comments and the indentation of the four style sheets (`tools/css_min.py`, `startup.md`): 163,760 → 146,479 B, gzip 40,016 → 31,535 B (-21 %), all before the first paint; sources untouched, same parsed rules in the browser.
- **Fonts: not on the path.** No font is requested before `ready`. Atkinson Hyperlegible Next is 2 files of 25 KB (`font-display: swap`), OpenDyslexic 2 files of ~105 KB read only when chosen. A subset would save at most ~30 KB after the paint and risk missing glyphs (Greek letters, arrows, sub- and superscripts in labels): not done.
- **Icons: not on the path.** One 4 KB PNG and one 6 KB SVG before `ready`; the app icons belong to the web manifest.

## 4. Shorter internal names (mangling): not done
- Upper bound, measured with a real minifier (terser, local names only, no top-level names) on the start-up list: 1,191,877 → 1,094,324 B, gzip 459,049 → 425,916 B (-33 KB, -7 %): about 13 ms at 20 Mbit/s, nothing on a repeat visit.
- Top-level names cannot be renamed: the classic scripts of the page share one global scope and are called by name from the tests and from each other. Local names need a full scope analysis (closures, `eval`, shorthand properties, destructuring): a parser the repo does not carry (no bundler, `CLAUDE.md`), or a hand-written one whose mistakes change behaviour silently. Error stacks would name `a`, `b`, `c`.
- Verdict: the gain is a tenth of what lever 5 gives and the risk is the highest of the five. Retry only if the repo adopts a real minifier for another reason.

## 5. Fewer separate files: done as start-up packs
- **What ships** (`tools/startup_packs.py`, `carica.js`; `startup.md`): 105 of the 115 classic scripts of the start-up list the loader still has to run travel in 6 JSON packs. The loader runs each as its own inline `<script>`, in the order of the list and one task each, allowed by its SHA-256 in the page's CSP. Nothing is joined, so every script keeps its strictness, its hoisting, its errors and the microtask checkpoint after it: the page ends with the same 1,802 globals and the `load` event after the last start-up script.
- The 10 kept as files depend on their own address: 9 have a dynamic `import()` (an inline script resolves it against the page, not against `static/`), one reads `document.currentScript`. They are preloaded and run at their turn. `shell.js`, `upload-helpers.js` and the 29 modules stay files too.

| Scenario | one file per script | start-up packs |
|---|---|---|
| first visit, ready, RTT 0 | 814 [709-871] | 676 [585-796] (-17 %) |
| first visit, ready, RTT 40 | 1107 [1037-1219] | 981 [869-1045] (-11 %) |
| repeat visit, ready, RTT 0 | 442 [420-479] | 364 [345-399] (-18 %) |
| repeat visit, ready, RTT 40 | 496 [479-551] | 410 [366-445] (-17 %) |
| first visit, RTT 40, 20 Mbit/s link | 1459 [1454-1461] | 1436 [1421-1480] |
| first visit, CPU ×4 (7 runs) | 1655 [1460-1820] | 1597 [1487-1960] |
| repeat visit, CPU ×4 (3 runs) | 1111 [1091-1210] | 954 [897-1042] (-14 %) |

- Requests before `ready` 250 → about 165; the packs are 319 KB of gzip against 352 KB for the same scripts one by one; `index.html` grows by 6.0 KB (4.6 KB of gzip) for the hashes. The first paint does not move. On a 20 Mbit/s link the first visit is bound by the engine download, so nothing changes there.
- What it costs: the packed scripts are in the site twice (the files stay for every other reader, the service worker's fill and the app's manifest carry both: +0.9 MB); after a deploy that changes a packed script, the next visit downloads the whole pack that holds it (about 55 KB of gzip) instead of that script alone; the desktop app does not use the packs (its own CSP has no hashes for them).
- **Routes tried first.** A plain join into one file is as fast (655 / 869 ms first visit, 387 / 391 ms repeat visit at RTT 0 / 40) but is not the same program: 75 scripts of the list are strict and 46 are not, in 26 runs; 151 forward references (`typeof name`, `window.name` of a later script) see hoisted names earlier; a script that throws stops the whole join. Packs whose scripts are made again from `blob:` URLs keep the behaviour but slow the repeat visit by 4 to 13 % (a `blob:` script costs more than a cache hit of the service worker).
- **What had to be found.** `fetch()` and inline scripts do not hold the page's `load` event, and four start-up scripts start work on it: an inner frame with an open document holds it. A script asked by name during the run would jump the list: its tag waits for the end of the list. A dynamic `import("./x.js")` in an inline script looks for `x.js` beside the page: such scripts stay files.

## Order
1. NAV-CACHE-DEFAULT (ready-made, the largest gain on real links for returning visitors; owner decision).
2. ENGINE-READERS-STUDY (the only lever on the first-visit download; study first).
