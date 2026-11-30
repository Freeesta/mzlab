Read docs/coda/BRIEF.md.

# IONNET-CHARGE2: `features.group` reads half of the doubly charged envelopes as charge 1

**Goal.** The isotope edges of `features.group` give one charge to one envelope: a doubly charged M, M+0.5017, M+1.0034 comes out as charge 2, 2, 2 and isotope index 0, 1, 2.

**Why.** AUDIT-A, S1, reproduced on `origin/main` fef1f149. In `crates/mzlab-feat/src/ionnet/net.rs`: (a) `iso_step` (`:35-58`) tries z = 1 first and keeps the first charge on an equal error (`best.is_some_and(|x| x.2 <= err)`); the 13C step at z = 1 (1.003355) is the 13C2 step at z = 2, so the pair M / M+1.0034 of a z = 2 envelope is read as z = 1. (b) `isotopes` keeps for each heavy row the one light partner with the smallest m/z error (`:76-79`), so between "M, z = 1" and "M+0.5017, z = 2" the measurement jitter decides. (c) `:93-95` writes `charge[b] = z; charge[a] = z`, overwriting the charge the light row already had. Measured on 1000 synthetic z = 2 envelopes (three rows, +-2 ppm jitter, default parameters, `max_charge` 2 from `steps/group.rs:53-57`): 507 come out as charge 1, 2, 1 and isotope index 0, 1, 1. The monoisotopic row then carries half the neutral mass into everything that reads the charge.

**Read first.** `crates/mzlab-feat/src/ionnet/net.rs`, `crates/mzlab-feat/src/ionnet/pairs.rs`, `crates/mzlab-feat/src/steps/group.rs`, the tests of `ionnet`; `grep -n 'ionnet' docs/agenti/INDICE.md`.

**Done means.** 1. Reproduce first: a test with seeded jittered z = 2 envelopes (rows correlated over the files) asserting charge 2, 2, 2 and index 0, 1, 2 for all of them; it fails today on about half. 2. The charge is decided per envelope, not per pair: when a correlated row sits at the half step, the +1.0034 row is its 13C2 at z = 2; a row never ends with a charge different from the edge that links it. State the rule in the module header. 3. A singly charged envelope (M, M+1.0034, M+2.0067, no half-step row) stays 1, 1, 1 and 0, 1, 2; a +1.0034 pair alone stays z = 1; the Cl/Br +2 steps keep their present answer (pin them in a test written before the change). 4. `max_charge` 3: one test with a z = 3 envelope. 5. Where two readings remain equally good, the edge note names both and the choice (the user decides); no silent pick. 6. Output order and bytes stay deterministic; goldens that change are listed in the PR body with the reason. 7. Parity site (.wasm) = app = CLI on a table that holds a z = 2 envelope, the wasm leg failing, not skipping, in CI; module size before and after in the PR body.

**Out of scope.** Adduct and loss edges, the correlation rule of `pairs.rs`, the isotope grouper of `features.detect` (row ISO-GROUPER-QUADRATIC).

**Follow-ups.** Closing step of the brief.
