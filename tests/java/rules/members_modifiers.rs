//! Members that gain or lose the static modifier, and fields that become final.

use super::builders::*;
use super::support::*;
use super_ast::languages::java::rules::field_now_final::FieldNowFinal;
use super_ast::languages::java::rules::field_now_instance::FieldNowInstance;
use super_ast::languages::java::rules::field_now_static::FieldNowStatic;
use super_ast::languages::java::rules::method_now_instance::MethodNowInstance;
use super_ast::languages::java::rules::method_now_static::MethodNowStatic;

#[test]
fn a_method_that_becomes_static_is_reported() {
    let old = snapshot(vec![container("public"), method("p.C#m()", "public", &[])]);
    let new = snapshot(vec![
        container("public"),
        method("p.C#m()", "public", &["static"]),
    ]);
    assert_eq!(reported(&run(&MethodNowStatic, &old, &new)), ["p.C#m()"]);
}

#[test]
fn a_static_method_that_stops_being_static_is_reported() {
    let old = snapshot(vec![
        container("public"),
        method("p.C#m()", "public", &["static"]),
    ]);
    let new = snapshot(vec![container("public"), method("p.C#m()", "public", &[])]);
    assert_eq!(reported(&run(&MethodNowInstance, &old, &new)), ["p.C#m()"]);
}

#[test]
fn a_field_that_becomes_static_is_reported() {
    let old = snapshot(vec![
        container("public"),
        sym("p.C.f", "field", "public", Some(C), &[]),
    ]);
    let new = snapshot(vec![
        container("public"),
        sym("p.C.f", "field", "public", Some(C), &["static"]),
    ]);
    assert_eq!(reported(&run(&FieldNowStatic, &old, &new)), ["p.C.f"]);
}

#[test]
fn a_static_field_that_stops_being_static_is_reported() {
    let old = snapshot(vec![
        container("public"),
        sym("p.C.f", "field", "public", Some(C), &["static"]),
    ]);
    let new = snapshot(vec![
        container("public"),
        sym("p.C.f", "field", "public", Some(C), &[]),
    ]);
    assert_eq!(reported(&run(&FieldNowInstance, &old, &new)), ["p.C.f"]);
}

#[test]
fn a_field_that_becomes_final_is_reported() {
    let old = snapshot(vec![
        container("public"),
        sym("p.C.f", "field", "public", Some(C), &[]),
    ]);
    let new = snapshot(vec![
        container("public"),
        sym("p.C.f", "field", "public", Some(C), &["final"]),
    ]);
    assert_eq!(reported(&run(&FieldNowFinal, &old, &new)), ["p.C.f"]);
}
