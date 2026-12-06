# apidiff metrics on the apidiff testdata set

The original Go tool, `golang.org/x/exp/cmd/apidiff`, was run on all 32 cases (16 breaking pairs and 16 identity pairs). The per-case verdicts and full output are in `apidiff-results.tsv` in this directory.

Positive means BREAKING. A case is TP when the label is BREAKING and apidiff reports "Incompatible changes:", FN when apidiff reports COMPATIBLE for a breaking label, FP when apidiff reports BREAKING for a compatible label, and TN when both agree on COMPATIBLE. ERR means apidiff exited non-zero, so no verdict was produced.

| Metric | Count |
| --- | --- |
| TP | 15 |
| FN | 0 |
| FP | 0 |
| TN | 15 |
| ERR | 2 |

ERR cases: `apidiff_generic_methods` (breaking pair) and `apidiff_generic_methods__identity` (identity pair). Both fail at the export step with the same reason: the case `go.mod` declares `go 1.22`, and apidiff reports "generic method requires go1.27 or later (-lang was set to go1.22; check go.mod)". The case source is not changed, so this is recorded as an ERR, not a verdict.

Sensitivity check, not counted above: in a scratch copy outside the repository, the `go.mod` of `apidiff_generic_methods` was changed to `go 1.27`. apidiff then exported and diffed successfully, reported BREAKING with five incompatible changes and one compatible addition, and so agrees with the label. This suggests the ERR is a language-version setting in the case, not a tool defect.

The pinned tool is `golang.org/x/exp/cmd/apidiff` at `v0.0.0-20261127181632-b10a66b71b35`, built with Go 1.27.1 through devbox (`go@1.27.1`), with the binary placed in the project-local `.gobin/` (gitignored).

Command used, run from each case's own directory with `GOBIN` set at install time:

```
apidiff -w <scratch>/old.export .      # run in cases/<id>/old
apidiff <scratch>/old.export .         # run in cases/<id>/new
```

A BREAKING verdict is taken when the second command prints "Incompatible changes:". Otherwise a zero exit is COMPATIBLE, and a non-zero exit from either command is ERR.

Match is yes when apidiff's verdict equals the case label. Across the 32 rows, 30 match, 2 are ERR and count as no. There is no verdict-level disagreement: every case that produced a verdict agrees with its label.
