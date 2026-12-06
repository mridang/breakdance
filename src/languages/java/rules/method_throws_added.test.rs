//! Unit tests for the checked exceptions a method's declaration adds, kept beside the code they
//! check.

use super::*;

/// The ancestors every test sees: none, unless a test gives a type some.
fn no_ancestors(_: &str) -> BTreeSet<String> {
    BTreeSet::new()
}

#[test]
fn a_checked_exception_the_old_declaration_lacks_is_added() {
    let added = checked_additions(&[], &["java.io.IOException".into()], no_ancestors);
    assert_eq!(added, ["java.io.IOException"]);
}

#[test]
fn an_unchecked_exception_is_not_added() {
    let added = checked_additions(
        &[],
        &["java.lang.IllegalStateException".into()],
        no_ancestors,
    );
    assert!(added.is_empty());
}

#[test]
fn an_exception_extending_an_unchecked_root_is_not_added() {
    let bad_input = |name: &str| match name {
        "p.BadInput" => BTreeSet::from(["java.lang.RuntimeException".to_string()]),
        _ => BTreeSet::new(),
    };
    let added = checked_additions(&[], &["p.BadInput".into()], bad_input);
    assert!(added.is_empty());
}

#[test]
fn an_exception_the_old_declaration_already_lists_is_not_added() {
    let io = ["java.io.IOException".to_string()];
    let added = checked_additions(&io, &io, no_ancestors);
    assert!(added.is_empty());
}

#[test]
fn a_subtype_of_an_exception_already_declared_is_not_added() {
    let disk = |name: &str| match name {
        "p.DiskException" => BTreeSet::from(["p.AppException".to_string()]),
        _ => BTreeSet::new(),
    };
    let added = checked_additions(
        &["p.AppException".into()],
        &["p.DiskException".into()],
        disk,
    );
    assert!(added.is_empty());
}

#[test]
fn only_the_unlisted_checked_exception_is_added_next_to_a_declared_one() {
    let before = ["java.io.IOException".to_string()];
    let after = [
        "java.io.IOException".to_string(),
        "java.lang.InterruptedException".to_string(),
    ];
    let added = checked_additions(&before, &after, no_ancestors);
    assert_eq!(added, ["java.lang.InterruptedException"]);
}
