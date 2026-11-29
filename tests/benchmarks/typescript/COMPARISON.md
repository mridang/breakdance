# TypeScript breakage detection: original tool vs IR rules

The 20 cases in `cases/` have labels in `labels.tsv`, hand-written before this run and not changed for it. The split (10 tuning, 10 held-out) is the one in `research/heldout-split.tsv`. Positive means breaking. Original tool: API Extractor 7.60.2, verdict is breaking when the new API report removes or changes any line of the old one. IR: super-ast built from master at deafc80, with TypeDoc 0.28.20 output read as JSON and as HTML, verdict from `ir check` exit code 1. Per-case verdicts are in `comparison.tsv`.

| Column | TP | FN | FP | TN |
|---|---|---|---|---|
| API Extractor (original) | 12 | 1 | 4 | 3 |
| IR, TypeDoc HTML | 12 | 1 | 0 | 7 |
| IR, TypeDoc JSON | 12 | 1 | 0 | 7 |

The two IR columns agree on all 20 cases, and both miss case 03 (added required interface member), where the API report only gains a line. The original tool disagrees with IR on 15 (added optional parameter) and 20 (renamed parameter), both of which it flags because the report text changes, while the IR rules see no breakage.
