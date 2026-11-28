# Java breakage: japicmp against the IR rules

This compares japicmp 0.27.0 with the Java IR rules (`super-ast ir check`) on the same 52 japicmp test cases. C002 and C034 do not compile on either side, so 50 cases are scored. Each case is labelled BREAKING or COMPATIBLE, and a verdict counts as BREAKING when the tool reports a binary-incompatible change on the case's class or one of its members. The per-case rows are in `comparison.tsv` next to this file.

Counts use BREAKING as the positive label.

| Tool | Split | TP | FN | FP | TN |
| --- | --- | --- | --- | --- | --- |
| japicmp 0.27.0 | tuning (26) | 15 | 0 | 0 | 11 |
| japicmp 0.27.0 | held-out (24) | 15 | 0 | 0 | 9 |
| IR, HTML (javadoc) | tuning (26) | 15 | 0 | 0 | 11 |
| IR, HTML (javadoc) | held-out (24) | 15 | 0 | 0 | 9 |
| IR, JSON (JsonDoclet) | tuning (26) | 15 | 0 | 0 | 11 |
| IR, JSON (JsonDoclet) | held-out (24) | 15 | 0 | 0 | 9 |

The three tools agree on every scored case, so there is no disagreement to report. That result is not evidence of the IR rules' accuracy on held-out cases: the Java rules were written against all 50 cases, so the held-out split is not independent, and the labels come from japicmp's own test suite, which makes japicmp's agreement close to a restatement of the labels.
