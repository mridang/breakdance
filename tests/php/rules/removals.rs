//! Removed declarations that the public-only removal rule does not see: free functions, and
//! protected members of classes that can be extended.

use super::*;

#[test]
fn a_free_function_the_new_snapshot_no_longer_declares_is_breaking() {
    let old = vec![sym("f", Kind::Function, Vis::Public)];
    let found = messages("FUNCTION_REMOVED", old, vec![]);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].0, "f");
}

#[test]
fn a_free_function_that_is_still_declared_is_not_removed() {
    let function = sym("f", Kind::Function, Vis::Public);
    assert!(run("FUNCTION_REMOVED", vec![function.clone()], vec![function]).is_empty());
}

#[test]
fn a_protected_member_removed_from_a_class_that_can_be_extended_is_breaking() {
    let old = vec![
        class("A"),
        member("A", "$p", Kind::Property, Vis::Protected),
    ];
    let found = run("PROTECTED_DECLARATION_REMOVED", old, vec![class("A")]);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].symbol, "A::$p");
}

#[test]
fn a_protected_member_removed_from_a_final_class_is_not_breaking() {
    let old = vec![
        modified(class("A"), &["final"]),
        member("A", "$p", Kind::Property, Vis::Protected),
    ];
    let new = vec![modified(class("A"), &["final"])];
    assert!(run("PROTECTED_DECLARATION_REMOVED", old, new).is_empty());
}

#[test]
fn a_protected_member_of_a_removed_class_is_left_to_the_class_rule() {
    let old = vec![
        class("A"),
        member("A", "$p", Kind::Property, Vis::Protected),
    ];
    assert!(run("PROTECTED_DECLARATION_REMOVED", old, vec![]).is_empty());
}

#[test]
fn a_private_member_removed_is_not_breaking() {
    let old = vec![class("A"), member("A", "$p", Kind::Property, Vis::Private)];
    assert!(run("PROTECTED_DECLARATION_REMOVED", old, vec![class("A")]).is_empty());
}

#[test]
fn a_removed_protected_method_is_reported_in_the_case_it_is_declared() {
    let old = vec![
        class("A"),
        member("A", "Helper()", Kind::Method, Vis::Protected),
    ];
    let found = run("PROTECTED_DECLARATION_REMOVED", old, vec![class("A")]);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].symbol, "A::Helper()");
    assert!(
        found[0].message.contains("A::Helper()"),
        "{}",
        found[0].message
    );
}

#[test]
fn a_protected_method_renamed_only_in_case_is_not_a_removal() {
    let old = vec![
        class("A"),
        member("A", "casingChanged()", Kind::Method, Vis::Protected),
    ];
    let new = vec![
        class("A"),
        member("A", "casingchanged()", Kind::Method, Vis::Protected),
    ];
    assert!(run("PROTECTED_DECLARATION_REMOVED", old, new).is_empty());
}

#[test]
fn a_protected_property_renamed_only_in_case_is_still_a_removal() {
    let old = vec![
        class("A"),
        member("A", "$Prop", Kind::Property, Vis::Protected),
    ];
    let new = vec![
        class("A"),
        member("A", "$prop", Kind::Property, Vis::Protected),
    ];
    let found = run("PROTECTED_DECLARATION_REMOVED", old, new);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].symbol, "A::$Prop");
}
