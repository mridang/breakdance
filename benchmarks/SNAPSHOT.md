# Benchmark snapshot

This file records the numbers from the benchmark runs so they do not have to be rerun. A run is
only repeated when the code under test changes. Each row names where the result came from.

Counts are TP (breaking change caught), FN (breaking change missed), FP (false alarm) and TN
(non-breaking case left alone). "IR" is the typed rules over the IR (`super-ast ir check`).

## Comparison with the original tools (same cases)

- **Java, japicmp 0.27.0:** tuning 15 / 0 / 0 / 11, held-out 15 / 0 / 0 / 9. IR HTML and IR JSON
  match japicmp on every scored case. The Java rules were written against all 50 cases, so the
  held-out result is not clean. Source: `languages/java/benchmarks/comparison.tsv` (commit 387f267).
- **Swift, SwiftPM diagnose:** SwiftPM matches its labels by construction (tuning 6 / 0 / 0 / 7,
  held-out 8 / 0 / 0 / 4). IR HTML: tuning 4 / 2 / 1 / 6, held-out 8 / 0 / 0 / 4. IR JSON identical
  to HTML. Misses: c07 (protocol requirement added) and c14 (generic constraint added). False alarm:
  spm06 (change only in a non-vended target). Source: `languages/swift/benchmarks/` (commit e2da8b4).

## IR rules against the old numbers (same cases, from the workers' reports)

- **Go:** HTML tuning 8 of 8, held-out 6 of 8, 0 false alarms. JSON 8 of 8 on both halves. Native
  diff on JSON: 9 of 16 strict, 15 of 16 lenient.
- **Python:** HTML 27 of 27, JSON 27 of 27, 0 false alarms. Labels are Griffe's own.
- **TypeScript:** 12 of 13 caught, 2 false alarms, identical on HTML and JSON. Same as the old Cozo rules.
- **Java:** 15 of 15 on both halves, identical on HTML and JSON. Contaminated held-out (see above).
- **Swift:** 12 of 14 caught, 1 false alarm, identical on HTML and JSON. Same as the old Cozo rules.
- **Dart:** HTML 4 of 4 tuning, 6 of 6 held-out; 3 false alarms in total; 8 cases ERR on HTML
  (Flutter SDK missing, dart doc crashes). Analyzer JSON has 4 false alarms.
- **.NET:** 14 of 14 caught on HTML and on JSON, 1 false alarm in held-out (case 06). Old native diff:
  8 of 14.
- **PHP:** JSON 74 of 117 caught with 124 false alarms; HTML 64 of 117 with 113 false alarms and 66
  ERR. Old Cozo: 71 of 117 on JSON, 60 on HTML. Most false alarms come from how the labels are scoped.
- **Rust:** IR recall about 0.57 to 0.59 on HTML and JSON, precision about 0.99. Native diff: about
  0.44 to 0.49. Old Cozo: 0.15 to 0.17. Only 92 of 270 breaking cases come from ported lints; most of
  the recall comes from OBJECT_REMOVED. HTML has 18 ERR (nightly-only `#![feature]`).
- **Ruby:** rules written; benchmark not completed (YARD was not available until the last step).

## Not completed

- Comparison runs against apidiff (Go), Griffe (Python), the TypeScript original tool, dart_apitool,
  Roave (PHP), DocFX/ApiCompat (.NET) and cargo-semver-checks (Rust) were stopped before they
  finished. Their partial outputs are not committed.
- Ruby IR benchmark: not run.

## Notes

- Every held-out number that was tuned after seeing results is marked in its source. None of the
  held-out splits is fully clean.
- Native diff numbers are from the old engine, which has been removed. They are kept here only for
  comparison.
