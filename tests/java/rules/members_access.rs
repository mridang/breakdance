//! Members that narrow their access or become final.

use super::builders::*;
use super::support::*;
use super_ast::languages::java::rules::member_visibility_narrowed::MemberVisibilityNarrowed;
use super_ast::languages::java::rules::method_final_added::MethodFinalAdded;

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
fn a_static_method_that_becomes_final_is_not_reported() {
    let old = snapshot(vec![
        container("public"),
        method("p.C#m()", "public", &["static"]),
    ]);
    let new = snapshot(vec![
        container("public"),
        method("p.C#m()", "public", &["static", "final"]),
    ]);
    assert!(run(&MethodFinalAdded, &old, &new).is_empty());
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
