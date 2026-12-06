//! Unit tests for `repr_transparent_removed`, kept beside the code they check.

use super::*;

#[test]
fn losing_repr_transparent_is_a_removal() {
    assert!(ReprTransparentRemoved::lost(
        &["transparent".to_string()],
        &[]
    ));
}

#[test]
fn keeping_repr_transparent_is_not_a_removal() {
    assert!(!ReprTransparentRemoved::lost(
        &["transparent".to_string()],
        &["transparent".to_string()]
    ));
}

#[test]
fn gaining_repr_transparent_is_not_a_removal() {
    assert!(!ReprTransparentRemoved::lost(
        &[],
        &["transparent".to_string()]
    ));
}
