//! Unit tests for `blanket_impl_removed`, kept beside the code they check.

use super::*;

/// A blanket impl the old trait lists and the new one does not is removed.
#[test]
fn a_blanket_impl_only_in_the_old_list_is_removed() {
    let old = vec!["impl<T: Debug> Source for T".to_string()];
    assert_eq!(missing(&old, &[]), old);
}

/// A blanket impl both versions list is not removed.
#[test]
fn a_blanket_impl_kept_by_the_new_trait_is_not_removed() {
    let both = vec!["impl<T: Debug> Source for T".to_string()];
    assert!(missing(&both, &both).is_empty());
}
