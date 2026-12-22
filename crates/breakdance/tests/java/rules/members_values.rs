//! Constant values, field types and return types that change.

use super::builders::*;
use super::support::*;
use breakdance::ir::taxonomy::Code;
use breakdance::languages::java::rules::constant_value_changed::ConstantValueChanged;
use breakdance::languages::java::rules::constant_value_removed::ConstantValueRemoved;
use breakdance::languages::java::rules::field_type_changed::FieldTypeChanged;
use breakdance::languages::java::rules::return_type_changed::ReturnTypeChanged;
use breakdance::model::Snapshot;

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
fn a_constant_that_loses_its_final_is_reported() {
    let old = snapshot(vec![
        container("public"),
        with_value(
            sym("p.C.f", "constant", "public", Some(C), &["static", "final"]),
            "0",
        ),
    ]);
    let new = snapshot(vec![
        container("public"),
        sym("p.C.f", "field", "public", Some(C), &["static"]),
    ]);
    assert_eq!(reported(&run(&ConstantValueRemoved, &old, &new)), ["p.C.f"]);
}

#[test]
fn a_constant_that_loses_its_static_is_reported() {
    let old = snapshot(vec![
        container("public"),
        with_value(
            sym("p.C.f", "constant", "public", Some(C), &["static", "final"]),
            "0",
        ),
    ]);
    let new = snapshot(vec![
        container("public"),
        with_value(sym("p.C.f", "field", "public", Some(C), &["final"]), "0"),
    ]);
    assert_eq!(reported(&run(&ConstantValueRemoved, &old, &new)), ["p.C.f"]);
}

#[test]
fn an_instance_field_with_a_literal_that_loses_its_final_is_not_reported() {
    let old = snapshot(vec![
        container("public"),
        with_value(sym("p.C.f", "field", "public", Some(C), &["final"]), "0"),
    ]);
    let new = snapshot(vec![
        container("public"),
        sym("p.C.f", "field", "public", Some(C), &[]),
    ]);
    assert!(run(&ConstantValueRemoved, &old, &new).is_empty());
}

#[test]
fn a_constant_that_keeps_its_value_is_not_reported_as_removed() {
    let constant = || {
        with_value(
            sym("p.C.f", "field", "public", Some(C), &["static", "final"]),
            "0",
        )
    };
    let old = snapshot(vec![container("public"), constant()]);
    let new = snapshot(vec![container("public"), constant()]);
    assert!(run(&ConstantValueRemoved, &old, &new).is_empty());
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

#[test]
fn a_constant_whose_value_changes_reports_the_old_and_new_value() {
    let old = snapshot(vec![
        container("public"),
        with_value(
            sym("p.C.f", "constant", "public", Some(C), &["static", "final"]),
            "0",
        ),
    ]);
    let new = snapshot(vec![
        container("public"),
        with_value(
            sym("p.C.f", "constant", "public", Some(C), &["static", "final"]),
            "1",
        ),
    ]);
    let found = run(&ConstantValueChanged, &old, &new);
    let facts = &found[0].facts;
    assert_eq!(facts.code, Code::ValueChanged);
    assert_eq!(facts.before.as_deref(), Some("0"));
    assert_eq!(facts.after.as_deref(), Some("1"));
    assert_eq!(facts.name, "f");
}

#[test]
fn a_constant_that_loses_its_constant_form_reports_the_old_value() {
    let old = snapshot(vec![
        container("public"),
        with_value(
            sym("p.C.f", "constant", "public", Some(C), &["static", "final"]),
            "0",
        ),
    ]);
    let new = snapshot(vec![
        container("public"),
        with_value(sym("p.C.f", "field", "public", Some(C), &["final"]), "0"),
    ]);
    let found = run(&ConstantValueRemoved, &old, &new);
    let facts = &found[0].facts;
    assert_eq!(facts.code, Code::ValueRemoved);
    assert_eq!(facts.before.as_deref(), Some("0"));
    assert_eq!(facts.kind, "constant");
    assert_eq!(facts.name, "f");
}

#[test]
fn a_field_whose_type_changes_reports_the_old_and_new_type() {
    let old = snapshot(vec![
        container("public"),
        with_type(sym("p.C.f", "field", "public", Some(C), &[]), "int"),
    ]);
    let new = snapshot(vec![
        container("public"),
        with_type(sym("p.C.f", "field", "public", Some(C), &[]), "long"),
    ]);
    let found = run(&FieldTypeChanged, &old, &new);
    let facts = &found[0].facts;
    assert_eq!(facts.code, Code::TypeChanged);
    assert_eq!(facts.before.as_deref(), Some("int"));
    assert_eq!(facts.after.as_deref(), Some("long"));
    assert_eq!(facts.name, "f");
}

#[test]
fn a_method_whose_return_type_changes_reports_the_old_and_new_return() {
    let old = snapshot(vec![
        container("public"),
        with_returns(method("p.C#m()", "public", &[]), "int"),
    ]);
    let new = snapshot(vec![
        container("public"),
        with_returns(method("p.C#m()", "public", &[]), "long"),
    ]);
    let found = run(&ReturnTypeChanged, &old, &new);
    let facts = &found[0].facts;
    assert_eq!(facts.code, Code::ReturnTypeChanged);
    assert_eq!(facts.before.as_deref(), Some("int"));
    assert_eq!(facts.after.as_deref(), Some("long"));
    assert_eq!(facts.name, "m");
}

/// An annotation type `p.Ann` with the element `a`, which has the given default, if any.
fn annotation(default: Option<&str>) -> Snapshot {
    let mut element = sym(
        "p.Ann#a()",
        "method",
        "public",
        Some("p.Ann"),
        &["abstract"],
    );
    if let Some(default) = default {
        element = with_value(element, default);
    }
    snapshot(vec![
        sym("p.Ann", "annotation", "public", None, &[]),
        element,
    ])
}

#[test]
fn an_annotation_element_that_gains_a_default_is_not_reported() {
    assert!(run_all(&annotation(None), &annotation(Some("\"\""))).is_empty());
}

#[test]
fn an_annotation_element_that_loses_or_changes_its_default_is_still_reported() {
    assert_eq!(
        run_all(&annotation(Some("\"\"")), &annotation(None)),
        [(
            "ANNOTATION_ELEMENT_DEFAULT_REMOVED".to_string(),
            "p.Ann#a()".to_string()
        )]
    );
    assert_eq!(
        run_all(&annotation(Some("\"x\"")), &annotation(Some("\"y\""))),
        [("API_CHANGED".to_string(), "p.Ann#a()".to_string())]
    );
}
