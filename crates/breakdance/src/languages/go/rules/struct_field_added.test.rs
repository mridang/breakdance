//! Unit tests for `struct_field_added`, kept beside the code they check.

use super::*;

/// The exported-name test: upper-case first letter only.
#[test]
fn only_upper_case_names_are_exported() {
    assert!(is_exported("Score"));
    assert!(!is_exported("score"));
    assert!(!is_exported("_Score"));
}
