//! Overloads: functions that share a name and differ in their parameter types are paired by those
//! types, so a new overload is not a change of the old one and a lost overload is a removal.

use crate::common::{lib_module, lib_page, page_findings, tokens};

/// The page of `func over(_ a: <ty>)` in the module `Lib`. DocC suffixes the URL of each overload
/// with a hash when two share a name, which the title does not carry.
fn overload(ty: &str, hash: Option<&str>) -> String {
    let declaration = tokens(&[
        ("keyword", "func"),
        ("text", " "),
        ("identifier", "over"),
        ("text", "("),
        ("externalParam", "_"),
        ("text", " "),
        ("internalParam", "a"),
        ("text", ": "),
        ("typeIdentifier", ty),
        ("text", ")"),
    ]);
    let page = lib_page(&["over(_:)"], "Function", &declaration);
    match hash {
        Some(hash) => page.replace("lib/over(_:)", &format!("lib/over(_:)-{hash}")),
        None => page,
    }
}

fn pages(overloads: &[(&str, &str)]) -> Vec<String> {
    let many = overloads.len() > 1;
    std::iter::once(lib_module())
        .chain(
            overloads
                .iter()
                .map(|(ty, hash)| overload(ty, many.then_some(*hash))),
        )
        .collect()
}

fn rows(old: &[(&str, &str)], new: &[(&str, &str)]) -> Vec<(&'static str, String)> {
    page_findings(&pages(old), &pages(new))
        .into_iter()
        .map(|f| (f.rule, f.message))
        .collect()
}

const INT: (&str, &str) = ("Int", "1aaaa");
const STRING: (&str, &str) = ("String", "2bbbb");
const DOUBLE: (&str, &str) = ("Double", "3cccc");

#[test]
fn an_overload_added_next_to_a_function_gives_no_finding() {
    assert_eq!(rows(&[INT], &[INT, STRING]), []);
    assert_eq!(rows(&[INT], &[STRING, INT]), []);
}

#[test]
fn an_overload_added_before_the_old_one_in_the_page_order_gives_no_finding() {
    assert_eq!(rows(&[STRING], &[INT, STRING]), []);
}

#[test]
fn an_overload_that_is_removed_is_reported_and_the_one_that_stays_is_not() {
    let found = rows(&[INT, STRING], &[INT]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].0, "OBJECT_DECLARATION_REMOVED");
    let found = rows(&[INT, STRING], &[STRING]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].0, "OBJECT_DECLARATION_REMOVED");
}

#[test]
fn a_function_whose_only_overload_changes_type_is_still_a_type_change() {
    let found = rows(&[INT], &[STRING]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].0, "PARAMETER_TYPE_CHANGED");
}

#[test]
fn overloads_that_do_not_change_give_no_finding() {
    assert_eq!(rows(&[INT, STRING], &[STRING, INT]), []);
}

#[test]
fn one_overload_replaced_by_another_is_a_removal() {
    let found = rows(&[INT, STRING], &[INT, DOUBLE]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].0, "OBJECT_DECLARATION_REMOVED");
}
