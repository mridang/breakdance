# Swift breakage detection: SwiftPM diagnose vs super-ast IR rules

Same 25 cases as `comparison.tsv`: 14 breaking, 11 non-breaking, split 13 tuning and 12 held-out (from `research/heldout-split.tsv`).

Labels come from `swift package diagnose-api-breaking-changes 1.2.3` runs on each case, which SwiftPM itself produced. For spm01 to spm06 the fixtures correspond to SwiftPM's own `APIDiffTests` (testSimpleAPIDiff, testMultiTargetAPIDiff, testAPIDiffAfterAddingNewTarget, testAPIDiffAfterRemovingTargetFromProduct, testCheckVendedModulesOnly), and their expected outcomes agree with those tests. The c-series cases were written by hand and labelled only by SwiftPM diagnose runs, with no SwiftPM test to check them against.

| Column | Split | TP | FN | FP | TN |
|---|---|---|---|---|---|
| SwiftPM diagnose | tuning | 6 | 0 | 0 | 7 |
| SwiftPM diagnose | held-out | 8 | 0 | 0 | 4 |
| IR, HTML (DocC) | tuning | 4 | 2 | 1 | 6 |
| IR, HTML (DocC) | held-out | 8 | 0 | 0 | 4 |
| IR, JSON (SymbolGraph) | tuning | 4 | 2 | 1 | 6 |
| IR, JSON (SymbolGraph) | held-out | 8 | 0 | 0 | 4 |

SwiftPM agrees with every label, which is expected since the labels come from it. The IR rules, in both HTML and JSON, miss c07 (protocol requirement added) and c14 (constraint added), and both flag spm06 (a change only in a non-vended target) as breaking when SwiftPM does not. HTML and JSON give identical verdicts on all 25 cases.
