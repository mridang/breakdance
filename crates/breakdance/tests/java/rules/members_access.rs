//! Members that narrow their access or become final.

use super::builders::*;
use super::support::*;
use breakdance::ir::taxonomy::Code;
use breakdance::languages::java::rules::member_visibility_narrowed::MemberVisibilityNarrowed;
use breakdance::languages::java::rules::method_final_added::MethodFinalAdded;

#[test]
fn a_method_that_becomes_final_is_reported_on_the_method() {
    let old = snapshot(vec![container("public"), method("p.C#m()", "public", &[])]);
    let new = snapshot(vec![
        container("public"),
        method("p.C#m()", "public", &["final"]),
    ]);
    assert_eq!(reported(&run(&MethodFinalAdded, &old, &new)), ["p.C#m()"]);
}

#[test]
fn a_static_method_that_becomes_final_is_reported() {
    let old = snapshot(vec![
        container("public"),
        method("p.C#m()", "public", &["static"]),
    ]);
    let new = snapshot(vec![
        container("public"),
        method("p.C#m()", "public", &["static", "final"]),
    ]);
    assert_eq!(reported(&run(&MethodFinalAdded, &old, &new)), ["p.C#m()"]);
}

#[test]
fn a_method_that_was_already_final_is_not_reported() {
    let old = snapshot(vec![
        container("public"),
        method("p.C#m()", "public", &["final"]),
    ]);
    let new = snapshot(vec![
        container("public"),
        method("p.C#m()", "public", &["final"]),
    ]);
    assert!(run(&MethodFinalAdded, &old, &new).is_empty());
}

#[test]
fn a_member_that_narrows_its_access_is_reported() {
    let old = snapshot(vec![container("public"), method("p.C#m()", "public", &[])]);
    let new = snapshot(vec![container("public"), method("p.C#m()", "private", &[])]);
    assert_eq!(
        reported(&run(&MemberVisibilityNarrowed, &old, &new)),
        ["p.C#m()"]
    );
}

#[test]
fn a_protected_method_of_a_public_class_that_becomes_private_is_reported() {
    let old = snapshot(vec![
        container("public"),
        method("p.C#m()", "protected", &[]),
    ]);
    let new = snapshot(vec![container("public"), method("p.C#m()", "private", &[])]);
    assert_eq!(
        reported(&run(&MemberVisibilityNarrowed, &old, &new)),
        ["p.C#m()"]
    );
}

#[test]
fn a_protected_method_that_becomes_package_private_is_reported() {
    let old = snapshot(vec![
        container("public"),
        method("p.C#m()", "protected", &[]),
    ]);
    let new = snapshot(vec![
        container("public"),
        method("p.C#m()", "internal", &[]),
    ]);
    assert_eq!(
        reported(&run(&MemberVisibilityNarrowed, &old, &new)),
        ["p.C#m()"]
    );
}

#[test]
fn a_protected_method_of_a_final_class_is_not_reported() {
    let final_class = sym("p.C", "class", "public", None, &["final"]);
    let old = snapshot(vec![
        final_class.clone(),
        method("p.C#m()", "protected", &[]),
    ]);
    let new = snapshot(vec![final_class, method("p.C#m()", "private", &[])]);
    assert!(run(&MemberVisibilityNarrowed, &old, &new).is_empty());
}

#[test]
fn a_public_method_of_a_final_class_that_becomes_private_is_reported() {
    let final_class = sym("p.C", "class", "public", None, &["final"]);
    let old = snapshot(vec![final_class.clone(), method("p.C#m()", "public", &[])]);
    let new = snapshot(vec![final_class, method("p.C#m()", "private", &[])]);
    assert_eq!(
        reported(&run(&MemberVisibilityNarrowed, &old, &new)),
        ["p.C#m()"]
    );
}

#[test]
fn an_inherited_protected_method_narrowed_in_its_superclass_is_reported_once() {
    let old = snapshot(vec![
        sym("p.B", "class", "public", None, &[]),
        sym("p.B#m()", "method", "protected", Some("p.B"), &[]),
        with_base(sym("p.C", "class", "public", None, &[])),
    ]);
    let new = snapshot(vec![
        sym("p.B", "class", "public", None, &[]),
        sym("p.B#m()", "method", "private", Some("p.B"), &[]),
        with_base(sym("p.C", "class", "public", None, &[])),
    ]);
    assert_eq!(
        reported(&run(&MemberVisibilityNarrowed, &old, &new)),
        ["p.B#m()"]
    );
}

#[test]
fn a_method_that_becomes_final_reports_the_modifier_on_the_method() {
    let old = snapshot(vec![container("public"), method("p.C#m()", "public", &[])]);
    let new = snapshot(vec![
        container("public"),
        method("p.C#m()", "public", &["final"]),
    ]);
    let found = run(&MethodFinalAdded, &old, &new);
    let facts = &found[0].facts;
    assert_eq!(facts.code, Code::ModifierAdded);
    assert_eq!(facts.modifier.as_deref(), Some("final"));
    assert_eq!(facts.kind, "method");
    assert_eq!(facts.name, "m");
    assert_eq!(facts.owner.as_deref(), Some(C));
}

#[test]
fn a_member_that_narrows_reports_the_old_and_new_access() {
    let old = snapshot(vec![container("public"), method("p.C#m()", "public", &[])]);
    let new = snapshot(vec![container("public"), method("p.C#m()", "private", &[])]);
    let found = run(&MemberVisibilityNarrowed, &old, &new);
    let facts = &found[0].facts;
    assert_eq!(facts.code, Code::AccessReduced);
    assert_eq!(facts.before.as_deref(), Some("public"));
    assert_eq!(facts.after.as_deref(), Some("private"));
    assert_eq!(facts.name, "m");
}

#[test]
fn a_method_that_becomes_final_in_a_final_class_is_not_reported() {
    let old = snapshot(vec![
        class("p.C", "public", &["final"]),
        method("p.C#m()", "public", &[]),
    ]);
    let new = snapshot(vec![
        class("p.C", "public", &["final"]),
        method("p.C#m()", "public", &["final"]),
    ]);
    assert!(run(&MethodFinalAdded, &old, &new).is_empty());
}
