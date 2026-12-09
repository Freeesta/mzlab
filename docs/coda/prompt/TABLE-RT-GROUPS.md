Read docs/coda/BRIEF.md.

# TABLE-RT-GROUPS: Rows of one RT gathered under a group

**Goal.** At unit mass one compound gives many rows at the same RT: isotopes, in-source fragments, adducts. In a time series they rise or fall together and hide the count of real compounds. Gather them in the feature table view with the step that already finds them.

**Read first.** `docs/agenti/ion-groups.md` (`features.companions`, `companions/1`), `docs/agenti/mzfeat-table-view.md`, the merged PR of `MAP-FEATURE-TABLE`.

**Done means.** (1) The table view can group rows by the edges of `companions/1`: a collapsible group row with the tallest ion, the member count and the shared class; nothing is removed or summed. (2) The map markers of one group share a shape. (3) The header states groups and rows. (4) Works when the step has not run: the view offers to run it. (5) e2e test on synthetic data; texts through `lang/` keys.

**Out of scope.** New grouping rules, high-resolution `features.group`.

**Follow-ups.** Closing step of the brief: the PR body's `## Queue` section lists this row to remove and one row plus prompt text per concrete follow-up.
