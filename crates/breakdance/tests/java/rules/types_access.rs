//! Breakages of a public type's access and supertypes, and types left to OBJECT_DECLARATION_REMOVED.

use super::builders::*;
use super::support::*;
use breakdance::ir::taxonomy::Code;
use breakdance::languages::java::rules::class_visibility_narrowed::ClassVisibilityNarrowed;
use breakdance::languages::java::rules::top_level_type_removed::TopLevelTypeRemoved;
use breakdance::languages::java::rules::type_supertype_removed::TypeSupertypeRemoved;

#[test]
fn a_public_class_that_becomes_package_private_is_reported() {
    let old = snapshot(vec![class("p.A", "public", &[])]);
    let new = snapshot(vec![class("p.A", "internal", &[])]);
    assert_eq!(
        reported(&run(&ClassVisibilityNarrowed, &old, &new)),
        ["p.A"]
    );
}

#[test]
fn a_class_nested_in_a_non_public_container_is_not_checked() {
    let old = snapshot(vec![
        class("p.Outer", "internal", &[]),
        sym("p.Outer.A", "class", "public", Some("p.Outer"), &[]),
    ]);
    let new = snapshot(vec![
        class("p.Outer", "internal", &[]),
        sym("p.Outer.A", "class", "private", Some("p.Outer"), &[]),
    ]);
    assert!(run(&ClassVisibilityNarrowed, &old, &new).is_empty());
}

#[test]
fn a_removed_supertype_is_reported() {
    let old = snapshot(vec![with_supers(
        class("p.A", "public", &[]),
        "extends",
        &["p.Base"],
    )]);
    let new = snapshot(vec![class("p.A", "public", &[])]);
    assert_eq!(reported(&run(&TypeSupertypeRemoved, &old, &new)), ["p.A"]);
}

#[test]
fn a_supertype_still_reached_through_a_new_supertype_is_not_reported() {
    let old = snapshot(vec![
        with_supers(class("p.A", "public", &[]), "extends", &["p.Base"]),
        class("p.Base", "public", &[]),
    ]);
    let new = snapshot(vec![
        with_supers(class("p.A", "public", &[]), "extends", &["p.Mid"]),
        with_supers(class("p.Mid", "public", &[]), "extends", &["p.Base"]),
        class("p.Base", "public", &[]),
    ]);
    assert!(run(&TypeSupertypeRemoved, &old, &new).is_empty());
}

#[test]
fn a_removed_public_top_level_class_is_reported() {
    let old = snapshot(vec![class("p.A", "public", &[])]);
    let new = snapshot(vec![]);
    assert_eq!(reported(&run(&TopLevelTypeRemoved, &old, &new)), ["p.A"]);
}

#[test]
fn a_removed_public_top_level_interface_with_no_members_is_reported() {
    let old = snapshot(vec![sym("p.I", "interface", "public", None, &[])]);
    let new = snapshot(vec![]);
    assert_eq!(reported(&run(&TopLevelTypeRemoved, &old, &new)), ["p.I"]);
}

#[test]
fn a_package_private_top_level_class_is_not_reported() {
    let old = snapshot(vec![class("p.A", "internal", &[])]);
    let new = snapshot(vec![]);
    assert!(run(&TopLevelTypeRemoved, &old, &new).is_empty());
}

#[test]
fn a_removed_nested_type_is_left_to_type_nested_removed() {
    let old = snapshot(vec![
        class("p.Outer", "public", &[]),
        sym("p.Outer.Inner", "class", "public", Some("p.Outer"), &[]),
    ]);
    let new = snapshot(vec![class("p.Outer", "public", &[])]);
    assert!(run(&TopLevelTypeRemoved, &old, &new).is_empty());
}

#[test]
fn a_top_level_type_that_is_still_declared_is_not_reported() {
    let old = snapshot(vec![class("p.A", "public", &[])]);
    let new = snapshot(vec![class("p.A", "public", &["final"])]);
    assert!(run(&TopLevelTypeRemoved, &old, &new).is_empty());
}

#[test]
fn a_public_class_that_narrows_reports_the_old_and_new_access() {
    let old = snapshot(vec![container("public")]);
    let new = snapshot(vec![container("internal")]);
    let found = run(&ClassVisibilityNarrowed, &old, &new);
    let facts = &found[0].facts;
    assert_eq!(facts.code, Code::AccessReduced);
    assert_eq!(facts.before.as_deref(), Some("public"));
    assert_eq!(facts.after.as_deref(), Some("internal"));
    assert_eq!(facts.name, "C");
}

#[test]
fn a_removed_top_level_type_reports_its_kind_and_name() {
    let old = snapshot(vec![class("p.A", "public", &[])]);
    let new = snapshot(vec![]);
    let found = run(&TopLevelTypeRemoved, &old, &new);
    let facts = &found[0].facts;
    assert_eq!(facts.code, Code::DeclarationRemoved);
    assert_eq!(facts.kind, "class");
    assert_eq!(facts.name, "A");
}

#[test]
fn a_removed_supertype_reports_the_dropped_supertype() {
    let old = snapshot(vec![with_supers(
        class("p.A", "public", &[]),
        "extends",
        &["p.Base"],
    )]);
    let new = snapshot(vec![class("p.A", "public", &[])]);
    let found = run(&TypeSupertypeRemoved, &old, &new);
    let facts = &found[0].facts;
    assert_eq!(facts.code, Code::ParentRemoved);
    assert_eq!(facts.before.as_deref(), Some("p.Base"));
    assert_eq!(facts.name, "A");
}
