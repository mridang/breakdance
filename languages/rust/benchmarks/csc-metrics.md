# cargo-semver-checks benchmark on the Rust corpus

Tool: cargo-semver-checks 0.51.0. Toolchain: nightly 1.102.0-nightly (20fe935d5 2026-11-23), rustdoc JSON format_version 61.

Command per case: `cargo semver-checks --manifest-path <case>/new/Cargo.toml --baseline-root <case>/old --color never`, run with the devbox nightly on PATH and one target dir per case.

Positive = oracle says Major or Minor. Prediction positive = cargo-semver-checks says Major or Minor. Recall = TP / (TP + FN). Precision = TP / (TP + FP). An ERR case (no verdict line) is never a prediction: it counts as FN when the oracle is breaking and is otherwise counted only in ERR. TP + FN + FP + TN + ERR = n. The exact column counts cases where the verdict equals the oracle level (Major, Minor or none), not only breaking or not.

Cases done: 200 of 287.

| split | n | TP | FN | FP | TN | ERR | recall | precision | exact level |
|---|---|---|---|---|---|---|---|---|---|
| tuning | 100 | 64 | 29 | 0 | 6 | 5 | 0.688 | 1.000 | 70/100 |
| heldout | 100 | 73 | 23 | 0 | 4 | 3 | 0.760 | 1.000 | 76/100 |
| all | 200 | 137 | 52 | 0 | 10 | 8 | 0.725 | 1.000 | 146/200 |

## ERR cases (8)

- attribute_proc_macro_missing (oracle Major, tuning): error: no crates with library targets selected, nothing to semver-check
- dependency_warnings_with_deny (oracle none, tuning): error: `cargo metadata` exited with an error: [1m[91merror[0m: no matching package named `warning_dependency` found
- derive_helper_attr_removed (oracle Major, heldout): error: no crates with library targets selected, nothing to semver-check
- derive_proc_macro_missing (oracle Major, tuning): error: no crates with library targets selected, nothing to semver-check
- function_like_proc_macro_missing (oracle Major, tuning): error: no crates with library targets selected, nothing to semver-check
- proc_macro_marked_deprecated (oracle Minor, tuning): error: no crates with library targets selected, nothing to semver-check
- proc_macro_now_doc_hidden (oracle Major, heldout): error: no crates with library targets selected, nothing to semver-check
- semver_trick_self_referential (oracle Major, heldout): error: `cargo metadata` exited with an error: [1m[91merror[0m: no matching package named `semver_trick_self_referential` found

## Verdict counts

oracle: Major=152, Minor=37, none=11

cargo-semver-checks: ERR=8, Major=137, none=55
