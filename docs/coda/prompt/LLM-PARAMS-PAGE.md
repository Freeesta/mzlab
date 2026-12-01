Read docs/coda/BRIEF.md.

# LLM-PARAMS-PAGE: the assistant page passes the measured estimate to the parameter proposals

**Goal.** In the site, the parameter proposals of the assistant quote the `estimate/1` of the open files, as `llm params FILE... --estimate` does in the CLI.

**Why.** `params_propose` of the `llm` `.wasm` and `llm/llm-worker.js` (`params.propose`, field `estimate`) already accept the `estimate/1` text and give the CLI bytes (`crates/mzlab-llm-wasm/src/tests_facts.rs`), but no page code measures it, so the site never shows the `estimate` member (`docs/agenti/llm-params.md`, "The estimate quoted next to a proposal").

**Read first.** `grep -n 'llm params\|llm-params' docs/agenti/INDICE.md`, then `docs/agenti/llm-params.md`; `mzlab/web/llm/llm-worker.js` (`params.propose`) and its caller; `docs/agenti/estimate.md` (Parity: the aggregator is `estimate_set` in the `rotte` `.wasm`, the per-file `estimates/1` is the Flow step `features.estimate` in `hr`); `docs/agenti/wasm-caps.md` (`rotte` is nearly full: do not grow it).

**Done means.** 1. The page collects the per-file `estimates/1` of the files the inspection read (first sample each), aggregates them with `estimate_set`, and passes the text as `estimate`. 2. The proposal card shows the quoted measure next to the rule's value (`lang/` keys, English only). 3. A test compares the page's answer with the bytes of `llm params DIR --estimate` (pattern: `tests_e2e/e2e_llm_fatti.py`). 4. If measuring in the page is too slow for large files, say so in the PR with the numbers.

**Out of scope.** Changing the rules or their values; applying the estimate to a plan.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
