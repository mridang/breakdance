# cargo-semver-checks benchmark on the Rust corpus

Tool: cargo-semver-checks 0.51.0. Toolchain: nightly 1.102.0-nightly (20fe935d5 2026-11-23), rustdoc JSON format_version 61.

Command per case: `cargo semver-checks --manifest-path <case>/new/Cargo.toml --baseline-root <case>/old --color never`, run with the devbox nightly on PATH and one target dir per case.

Positive = oracle says Major or Minor. Prediction positive = cargo-semver-checks says Major or Minor. Recall = TP / (TP + FN). Precision = TP / (TP + FP). An ERR case (no verdict line) is never a prediction: it counts as FN when the oracle is breaking and is otherwise counted only in ERR. TP + FN + FP + TN + ERR = n. The exact column counts cases where the verdict equals the oracle level (Major, Minor or none), not only breaking or not.

Cases done: 120 of 287.

| split | n | TP | FN | FP | TN | ERR | recall | precision | exact level |
|---|---|---|---|---|---|---|---|---|---|
| tuning | 60 | 31 | 23 | 0 | 5 | 4 | 0.574 | 1.000 | 36/60 |
| heldout | 60 | 46 | 12 | 0 | 2 | 1 | 0.793 | 1.000 | 47/60 |
| all | 120 | 77 | 35 | 0 | 7 | 5 | 0.688 | 1.000 | 83/120 |

## ERR cases (5)

- attribute_proc_macro_missing (oracle Major, tuning): error: no crates with library targets selected, nothing to semver-check
- dependency_warnings_with_deny (oracle none, tuning): error: `cargo metadata` exited with an error: [1m[91merror[0m: no matching package named `warning_dependency` found
- derive_helper_attr_removed (oracle Major, heldout): error: no crates with library targets selected, nothing to semver-check
- derive_proc_macro_missing (oracle Major, tuning): error: no crates with library targets selected, nothing to semver-check
- function_like_proc_macro_missing (oracle Major, tuning): error: no crates with library targets selected, nothing to semver-check

## Verdict counts

oracle: Major=88, Minor=24, none=8

cargo-semver-checks: ERR=5, Major=77, none=38
