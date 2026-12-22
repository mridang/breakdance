//! Findings for removed interfaces, packages and types read from gopages pages: a container that
//! is removed is one change, and the findings call each declaration by what it is.

use super::gopages::{consts, func, messages, method, page_at, reported, ty};
use crate::common::html_findings;

/// The messages between the two sets of packages, each given as `(path, body)`.
fn packages(old: &[(&str, String)], new: &[(&str, String)]) -> Vec<String> {
    let pages = |set: &[(&str, String)]| -> Vec<String> {
        set.iter().map(|(path, body)| page_at(path, body)).collect()
    };
    let (old, new) = (pages(old), pages(new));
    let old: Vec<&str> = old.iter().map(String::as_str).collect();
    let new: Vec<&str> = new.iter().map(String::as_str).collect();
    html_findings(&old, &new)
        .into_iter()
        .map(|f| f.message)
        .collect()
}

#[test]
fn a_removed_interface_is_reported_once() {
    let old = ty("Kept", "type Kept int") + &ty("Gone", "type Gone interface {\n\tA()\n\tB()\n}");
    let found = messages(&old, &ty("Kept", "type Kept int"));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("Gone was removed"), "{found:?}");
}

#[test]
fn a_removed_struct_with_methods_is_reported_once() {
    let old = ty("Kept", "type Kept int")
        + &ty("Gone", "type Gone struct {\n\tX int\n}")
        + &method("Gone", "Do", "func (g Gone) Do()");
    let found = messages(&old, &ty("Kept", "type Kept int"));
    assert_eq!(found.len(), 1, "{found:?}");
}

#[test]
fn a_removed_package_is_reported_once() {
    let kept = ("ex.com/m/p", func("Keep", "func Keep()"));
    let gone = ("ex.com/m/p/gone", func("Hello", "func Hello()"));
    let found = packages(&[kept.clone(), gone], &[kept]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("package p was removed"), "{found:?}");
}

#[test]
fn a_member_removed_from_a_kept_container_is_still_reported() {
    let old = ty("I", "type I interface {\n\tA()\n\tB()\n}");
    reported(
        &old,
        &ty("I", "type I interface {\n\tA()\n}"),
        "B was removed",
    );
    let old = ty("S", "type S struct {\n\tX int\n}") + &method("S", "Do", "func (s S) Do()");
    reported(
        &old,
        &ty("S", "type S struct {\n\tX int\n}"),
        "Do was removed",
    );
}

#[test]
fn a_function_removed_from_a_kept_package_is_still_reported() {
    let kept = (
        "ex.com/m/p",
        func("Keep", "func Keep()") + &func("Drop", "func Drop()"),
    );
    let slim = ("ex.com/m/p", func("Keep", "func Keep()"));
    let found = packages(&[kept], &[slim]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("Drop was removed"), "{found:?}");
}

#[test]
fn a_defined_type_is_called_a_defined_type_and_an_alias_a_type_alias() {
    let old = ty("ID", "type ID string") + &ty("Al", "type Al = string");
    let new = ty("ID", "type ID int") + &ty("Al", "type Al = int");
    let found = messages(&old, &new).join("\n");
    assert!(
        found.contains("The type of the defined type ID changed from string to int"),
        "{found}"
    );
    assert!(
        found.contains("The type of the type alias Al changed from string to int"),
        "{found}"
    );
    let found = messages(&old, "").join("\n");
    assert!(found.contains("The defined type ID was removed"), "{found}");
    assert!(found.contains("The type alias Al was removed"), "{found}");
}

#[test]
fn a_removed_constant_is_reported_with_its_kind() {
    let found = messages(&consts("const Gone = 1"), &consts("const Kept = 1"));
    assert!(
        found
            .iter()
            .any(|m| m.contains("The constant Gone was removed")),
        "{found:?}"
    );
}
