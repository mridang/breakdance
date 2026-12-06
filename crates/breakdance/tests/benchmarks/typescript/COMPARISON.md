# TypeScript breakage detection: original tool vs IR rules

The 20 cases in `cases/` have labels in `labels.tsv`, hand-written before this run and not changed for it. The split (10 tuning, 10 held-out) is the one in `research/heldout-split.tsv`. Positive means breaking. Original tool: API Extractor 7.60.2, verdict is breaking when the new API report removes or changes any line of the old one. IR: breakdance built from master at deafc80, with TypeDoc 0.28.20 output read as HTML (JSON input was removed), verdict from `ir check` exit code 1. Per-case verdicts are in `comparison.tsv`.

| Column | TP | FN | FP | TN |
|---|---|---|---|---|
| API Extractor (original) | 12 | 1 | 4 | 3 |
| IR, TypeDoc HTML | 13 | 0 | 0 | 7 |

The IR column catches all 13 breaking cases, including case 03 (added required interface member), which the API report misses, and reports no false alarm. The original tool flags 15 (added optional parameter), 18, 19 and 20 (renamed parameter) because the report text changes, while the IR rules see no breakage in them.
