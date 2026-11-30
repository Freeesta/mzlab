Read docs/coda/BRIEF.md.

# CLI-ERROR-NEXT-STEP: Errors that name the wrong cause or no next step

**Goal.** Each error below names the real cause in `params` and the next call in `hint`, so an agent recovers in one step.

**Why.** S2: `docs/agenti/cli-agenti.md` promises errors that name the next step. These five send the agent to the wrong place or nowhere, most with an empty `hint`.

**Read first.** `docs/agenti/cli-agenti.md` (errors, `hint`, exit codes); `crates/mzlab-cli/src/exit.rs` (:53), `contract.rs`, `trace_cmd.rs` (:201); `crates/mzlab-core/src/channels/routes.rs` (:50, :69); `crates/mzlab-feat/src/flow_screen_suspects/source.rs` (:227-246).

**Evidence.** Audit of the CLI as an agent on `origin/main` 5c74fbf, synthetic files of `tools/dati_sintetici.py`; re-check before coding.
- `trace chrom B_MRM-t0.mzML --id 0` (also `1`, `99`): exit 5 `err.canali.unknown`, `hint` "". Neither the ids of the file (`srm:364.1>194.1@20`, ...) nor `file channels FILE` is named. `--channel 1` (the flag of the sibling `raw scan`): "unknown option --channel", `hint` "".
- `screen.suspects@1` with a CSV `name,formula`: `err.flow.screen.csv` "The suspect list suspects.csv has no mass, formula or SMILES column". The file has a formula; what is missing is an InChIKey or SMILES column (`source.rs:245`).
- `error.badIndex` ("The index of this file is incomplete or damaged ... Remove the index and build it again") is the answer to a windows file that is not JSON (`peak table`, fixed in PEAK-TABLE-WINDOWS) and to a step that reads a half-written input, with `params` `{}`: no file is named.
- `flow steps --id tp.generate --template` names its input `parent.csv`; a CSV with a header gives `error.grafo.smiles` "The structure “name,smiles” cannot be read". `--template` of `report.methods` names `run.csv` for a `run-report/2` JSON. No template input has a `type`.
- `err.cli.file`: `params.path` is "bigref: No such file or directory (os error 2)" for one command and the bare path for another; `hint` "".

**Done means.**
1. One process test per bullet, failing today, that pins `error_key`, `params` and a non-empty `hint`.
2. An unknown channel id answers with the ids the file has (or the first ten and the count) and `mzlab-cli file channels FILE` in `hint`; an unknown flag that a sibling command accepts under another name says the right flag.
3. The suspect-list message names the columns that are missing, from the ones it looked for.
4. `error.badIndex` is raised only for an index, with the file in `params`; other unreadable inputs get their own key.
5. The template names each input with the extension of its real format and its `type`, and the example in the title of the port says what the file holds.
6. `params.path` is the path alone, the OS text is in `params.detail`.
7. A key that changes is listed in the PR body as a contract change (an Italian word in a key, `canali`, `grafo`, changes only with the owner's word: AUDIT-CLI-LOW, item 11). The site shows the same messages from the same keys. Guards not raised.

**Out of scope.** The cases of CLI-CONTRACT-EDGES; catalog flags (CATALOG-PATH-FLAGS).

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
