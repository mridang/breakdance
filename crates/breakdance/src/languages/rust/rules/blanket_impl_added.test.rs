//! Unit tests for `blanket_impl_added`, kept beside the code they check.

use super::*;

/// A blanket impl that the new trait lists and the old one does not is added.
#[test]
fn a_blanket_impl_only_in_the_new_list_is_missing_from_the_old() {
    let new = vec!["impl<T: Debug> Source for T".to_string()];
    assert_eq!(missing(&new, &[]), new);
}

/// A blanket impl both lists hold is not added.
#[test]
fn a_blanket_impl_in_both_lists_is_not_missing() {
    let both = vec!["impl<T: Debug> Source for T".to_string()];
    assert!(missing(&both, &both).is_empty());
}
