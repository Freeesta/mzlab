Read docs/coda/BRIEF.md.

# AI-STRUCTURE-PANEL: Ask the assistant for structures from the feature view

**Goal.** In the feature view (site and app), behind the assistant's opt-in, a button "Propose structures" shows the text card of `structure-task/1` first; on "Send" the page makes one model call with it and shows `structure-proposals/1`: each structure drawn, its check, formula, ion deltas, pros and cons, with Accept / Edit (opens Draw) / Discard. Accept writes the structure as the user's choice (actor `user`); the level is never set by it.

**Why.** mzflow study row 16 (`docs/studies/MZFLOW_STUDY.md` §5, §6 "assistant privacy"): AI-FEATURE-PROPOSAL built the task and the check in Rust (`docs/agenti/llm-structures.md`) but no page calls them.

**Read first.** `docs/agenti/llm-structures.md`, `llm-subagents.md` (reader runner, prompts, `assist-roles-1.json`), `llm.md` (transport, consent, `llmlog/1`), `actor.md`.

**Already on main (checked 5 Dec).** `structure_task` / `structure_proposals` in the molkit `.wasm`, `feat/grafo` kinds in the app, `mzlab-cli llm context REQUEST.json`. No page, role, prompt file or recording.

**Done means.** 1. The panel on site and app, the card shown before any request, one call per click, logged in `llmlog/1`. 2. A role in `assist-roles-1.json` with its model and a recorded answer replayed in an e2e without network. 3. Accept/Edit/Discard, with a test that the assistant never writes a level or overwrites a user structure.

**Out of scope.** A local model; new CLI catalog entries.

**Follow-ups.** Closing step of the brief: delete your row and this file; delete your id from the `needs first` cells; name each concrete follow-up in the PR body and add its row and prompt.
