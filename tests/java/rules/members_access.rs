//! Members that narrow their access or become final.

use super::builders::*;
use super::support::*;
use super_ast::languages::java::rules::member_less_accessible::MemberLessAccessible;
use super_ast::languages::java::rules::method_now_final::MethodNowFinal;

#[test]
fn a_method_that_becomes_final_is_reported_on_the_method() {
    let old = snapshot(vec![container("public"), method("p.C#m()", "public", &[])]);
    let new = snapshot(vec![
        container("public"),
        method("p.C#m()", "public", &["final"]),
    ]);
    assert_eq!(reported(&run(&MethodNowFinal, &old, &new)), ["p.C#m()"]);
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
    assert!(run(&MethodNowFinal, &old, &new).is_empty());
}

#[test]
fn a_member_that_narrows_its_access_is_reported() {
    let old = snapshot(vec![container("public"), method("p.C#m()", "public", &[])]);
    let new = snapshot(vec![container("public"), method("p.C#m()", "private", &[])]);
    assert_eq!(
        reported(&run(&MemberLessAccessible, &old, &new)),
        ["p.C#m()"]
    );
}
