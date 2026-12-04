//! Constant values, field types and return types that change.

use super::builders::*;
use super::support::*;
use super_ast::languages::java::rules::constant_value_changed::ConstantValueChanged;
use super_ast::languages::java::rules::field_type_changed::FieldTypeChanged;
use super_ast::languages::java::rules::return_type_changed::ReturnTypeChanged;

#[test]
fn a_constant_whose_value_changes_is_reported() {
    let constant = |value: &str| {
        with_value(
            sym("p.C.K", "constant", "public", Some(C), &["static", "final"]),
            value,
        )
    };
    let old = snapshot(vec![container("public"), constant("1")]);
    let new = snapshot(vec![container("public"), constant("2")]);
    assert_eq!(reported(&run(&ConstantValueChanged, &old, &new)), ["p.C.K"]);
}

#[test]
fn a_field_whose_type_changes_is_reported() {
    let old = snapshot(vec![
        container("public"),
        with_type(sym("p.C.f", "field", "public", Some(C), &[]), "int"),
    ]);
    let new = snapshot(vec![
        container("public"),
        with_type(sym("p.C.f", "field", "public", Some(C), &[]), "long"),
    ]);
    assert_eq!(reported(&run(&FieldTypeChanged, &old, &new)), ["p.C.f"]);
}

#[test]
fn a_method_whose_return_type_changes_is_reported() {
    let old = snapshot(vec![
        container("public"),
        with_returns(method("p.C#m()", "public", &[]), "int"),
    ]);
    let new = snapshot(vec![
        container("public"),
        with_returns(method("p.C#m()", "public", &[]), "long"),
    ]);
    assert_eq!(reported(&run(&ReturnTypeChanged, &old, &new)), ["p.C#m()"]);
}
