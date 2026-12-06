//! Unit tests for `reexport_removed`, kept beside the code they check.

use super::*;

/// The name of a re-export that the new snapshot no longer lists is dropped.
#[test]
fn a_name_the_new_list_lacks_is_dropped() {
    let before = vec!["krate::spike::Sq".to_string()];
    assert_eq!(dropped(&before, &[]), vec!["krate::spike::Sq".to_string()]);
}

/// A name that both lists keep is not dropped.
#[test]
fn a_name_both_lists_keep_is_not_dropped() {
    let both = vec!["krate::spike::Sq".to_string()];
    assert!(dropped(&both, &both).is_empty());
}

/// A new name added beside the old one is not a removal.
#[test]
fn a_name_only_added_is_not_dropped() {
    let after = vec!["krate::spike::Sq".to_string()];
    assert!(dropped(&[], &after).is_empty());
}
