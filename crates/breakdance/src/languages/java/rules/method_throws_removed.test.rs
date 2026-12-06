//! Unit tests for the checked exceptions a method's declaration drops, kept beside the code they
//! check.

use super::*;

/// The ancestors every test sees: none, unless a test gives a type some.
fn no_declared(_: &str) -> BTreeSet<String> {
    BTreeSet::new()
}

/// The supertypes of a name with only the JDK table to go on.
fn jdk(name: &str) -> BTreeSet<String> {
    supertypes(name, no_declared)
}

#[test]
fn a_checked_exception_the_new_declaration_drops_is_removed() {
    let removed = checked_removals(&["java.io.IOException".into()], &[], jdk);
    assert_eq!(removed, ["java.io.IOException"]);
}

#[test]
fn an_unchecked_exception_the_new_declaration_drops_is_not_removed() {
    let removed = checked_removals(&["java.lang.IllegalStateException".into()], &[], jdk);
    assert!(removed.is_empty());
}

#[test]
fn an_exception_extending_an_unchecked_root_is_not_removed() {
    let bad_input = |name: &str| match name {
        "p.BadInput" => BTreeSet::from(["java.lang.RuntimeException".to_string()]),
        _ => BTreeSet::new(),
    };
    let removed = checked_removals(&["p.BadInput".into()], &[], |n| supertypes(n, bad_input));
    assert!(removed.is_empty());
}

#[test]
fn java_lang_exception_itself_is_not_removed() {
    let removed = checked_removals(&["java.lang.Exception".into()], &[], jdk);
    assert!(removed.is_empty());
}

#[test]
fn an_unknown_exception_is_not_removed_because_its_checked_status_is_unknown() {
    let removed = checked_removals(&["p.Mystery".into()], &[], jdk);
    assert!(removed.is_empty());
}

#[test]
fn an_unchanged_declaration_removes_nothing() {
    let io = ["java.io.IOException".to_string()];
    let removed = checked_removals(&io, &io, jdk);
    assert!(removed.is_empty());
}

#[test]
fn a_subtype_replacing_its_checked_supertype_is_not_removed() {
    let removed = checked_removals(
        &["java.io.IOException".into()],
        &["java.io.FileNotFoundException".into()],
        jdk,
    );
    assert!(removed.is_empty());
}

#[test]
fn a_supertype_replacing_a_listed_subtype_is_not_removed() {
    let removed = checked_removals(
        &[
            "java.io.FileNotFoundException".into(),
            "java.io.IOException".into(),
        ],
        &["java.io.IOException".into()],
        jdk,
    );
    assert!(removed.is_empty());
}

#[test]
fn a_removed_exception_next_to_an_unrelated_kept_one_is_removed() {
    let removed = checked_removals(
        &["java.io.IOException".into()],
        &["java.lang.InterruptedException".into()],
        jdk,
    );
    assert_eq!(removed, ["java.io.IOException"]);
}

#[test]
fn a_snapshot_type_reaches_the_jdk_checked_root_through_a_jdk_superclass() {
    let disk = |name: &str| match name {
        "p.DiskException" => BTreeSet::from(["java.io.IOException".to_string()]),
        _ => BTreeSet::new(),
    };
    let up = supertypes("p.DiskException", disk);
    assert!(up.contains("java.io.IOException"));
    assert!(up.contains("java.lang.Exception"));
}

#[test]
fn a_jdk_exception_reaches_its_checked_root_through_the_table() {
    let up = jdk("java.lang.ClassNotFoundException");
    assert!(up.contains("java.lang.ReflectiveOperationException"));
    assert!(up.contains("java.lang.Exception"));
}
