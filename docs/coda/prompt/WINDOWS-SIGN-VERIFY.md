Read docs/coda/BRIEF.md.

# WINDOWS-SIGN-VERIFY: check the Windows signature in CI

**Goal.** After the first working Windows signing (whichever route the owner chooses): add a `Get-AuthenticodeSignature` check to the Windows job and sign the inner `mzlab.exe` too (Tauri `signCommand`).

**Read first.** the Windows signing area file named by `docs/agenti/INDICE.md` (grep `signing`).

**Done means.** the Windows job fails on an unsigned installer or exe once signing is on. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
