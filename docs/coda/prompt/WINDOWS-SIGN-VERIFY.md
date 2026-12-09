Read docs/coda/BRIEF.md.

# WINDOWS-SIGN-VERIFY: check the Windows signature in CI

**Goal.** After the first approved SignPath signing: add a `Get-AuthenticodeSignature` check to the Windows job and sign the inner `mzlab.exe` too (Tauri `signCommand`).

**Read first.** `docs/code-signing-policy.md`, the Windows signing area file named by `docs/agenti/INDICE.md` (grep `SignPath`).

**Done means.** the Windows job fails on an unsigned installer or exe once signing is on. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
