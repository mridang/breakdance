# cargo-semver-checks benchmark on the Rust corpus

Tool: cargo-semver-checks 0.51.0. Toolchain: nightly 1.102.0-nightly (20fe935d5 2026-11-23), rustdoc JSON format_version 61.

Command per case: `cargo semver-checks --manifest-path <case>/new/Cargo.toml --baseline-root <case>/old --color never`, run with the devbox nightly on PATH and one target dir per case.

Positive = oracle says Major or Minor. Prediction positive = cargo-semver-checks says Major or Minor. Recall = TP / (TP + FN). Precision = TP / (TP + FP). An ERR case (no verdict line) is never a prediction: it counts as FN when the oracle is breaking and as TN otherwise. TP + FN + FP + TN = n, and ERR is the subset of those misses and negatives that got no verdict. The exact column counts cases where the verdict equals the oracle level (Major, Minor or none), not only breaking or not.

Cases done: 287 of 287.

| split | n | TP | FN | FP | TN | ERR | recall | precision | exact level |
|---|---|---|---|---|---|---|---|---|---|
| tuning | 144 | 93 | 40 | 0 | 11 | 4 | 0.699 | 1.000 | 104/144 |
| heldout | 143 | 105 | 32 | 0 | 6 | 2 | 0.766 | 1.000 | 110/143 |
| all | 287 | 198 | 72 | 0 | 17 | 6 | 0.733 | 1.000 | 214/287 |

## ERR cases (6)

- attribute_proc_macro_missing (oracle Major, tuning): error: no crates with library targets selected, nothing to semver-check
- derive_helper_attr_removed (oracle Major, heldout): error: no crates with library targets selected, nothing to semver-check
- derive_proc_macro_missing (oracle Major, tuning): error: no crates with library targets selected, nothing to semver-check
- function_like_proc_macro_missing (oracle Major, tuning): error: no crates with library targets selected, nothing to semver-check
- proc_macro_marked_deprecated (oracle Minor, tuning): error: no crates with library targets selected, nothing to semver-check
- proc_macro_now_doc_hidden (oracle Major, heldout): error: no crates with library targets selected, nothing to semver-check

## Verdict counts

oracle: Major=219, Minor=51, none=17

cargo-semver-checks: ERR=6, Major=197, Minor=1, none=83
