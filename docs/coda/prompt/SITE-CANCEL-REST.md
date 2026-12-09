Read docs/coda/BRIEF.md.

# SITE-CANCEL-REST: the rest of the Cancel and worker bugs

**Goal.** Start after the PR «Cancel of one job no longer ends the other requests of the worker» merges (check main). Still open from the hunt: `rust-nativo-pagina.js` ignores Cancel during the quota check (the stale worker is never aborted; `makeConvertCentroids` has the fix); cancelled conversions leave a partial mzML in OPFS `conv/` (one swallowed `removeEntry`); `flow/lazy/flow-web-run.js` `getPool()` has no memoised promise (two pools on first Flow open); suspected: pool budget raise not re-entrant (`flow/lazy/flow-live-jobs.js`), a new Flow session leaves old jobs running. From the site bug hunt of 7 December 2026 (re-checked on main on 9 December: still present).

**Read first.** `mzlab/web/rust-nativo-pagina.js`, `flow/lazy/flow-web-run.js`, `flow/lazy/flow-live-jobs.js`, `tests/bridge_node.mjs`.

**Done means.** a node test per confirmed bug (fake Worker pattern of `tests/bridge_node.mjs`); the suspected ones fixed or closed with evidence. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
