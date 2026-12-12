Read docs/coda/BRIEF.md.

# LIB-RED-FLAGS: Warning pills under the best candidate

**Goal.** Under the best candidate a row of short pills that point out what argues against it: lead over the second structure (the «distinct» gate already in `LIVELLI.assess`), possible in-source fragment of a heavier co-eluting ion, presence in the blank, co-eluting adducts ([M+Na]+, [M+NH4]+, [2M+H]+) that confirm the molecular ion. Each pill says its number in the tooltip.

**Why.** Shows the evidence instead of a bare level (CLAUDE.md: the user decides).

**Reuse.** Ion families and in-source fragments: `crates/mzlab-feat/src/family.rs`, `famrecord.rs`; blank: `table compare` (`compare/1`); levels: `mzlab/web/libreria.js` `assess`.

**Read first.** `docs/agenti/spectral-match.md`, `mzlab/web/ident-pannello.js` (the «Libraries» tab after the redesign chosen by the owner on 11 Dec 2026).

**Done means.** 1. Every flag from an existing engine function, through a route with CLI parity. 2. LR shows only what has meaning at unit resolution. 3. e2e on synthetic data with one flag of each kind.

**Out of scope.** Blocking the assignment.

**Follow-ups.** Closing step of the brief.
