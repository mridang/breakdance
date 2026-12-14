//! Removed members of public containers, declared or inherited.

use super::builders::*;
use super::support::*;
use breakdance::ir::taxonomy::Code;
use breakdance::languages::java::rules::constructor_declaration_removed::ConstructorDeclarationRemoved;
use breakdance::languages::java::rules::enum_constant_removed::EnumConstantRemoved;
use breakdance::languages::java::rules::field_declaration_removed::FieldDeclarationRemoved;
use breakdance::languages::java::rules::method_declaration_removed::MethodDeclarationRemoved;
use breakdance::languages::java::rules::type_nested_removed::TypeNestedRemoved;

#[test]
fn a_public_method_removed_from_a_public_class_is_reported() {
    let old = snapshot(vec![container("public"), method("p.C#m()", "public", &[])]);
    let new = snapshot(vec![container("public")]);
    assert_eq!(
        reported(&run(&MethodDeclarationRemoved, &old, &new)),
        ["p.C#m()"]
    );
}

#[test]
fn a_method_still_declared_with_the_same_signature_is_not_removed() {
    let old = snapshot(vec![container("public"), method("p.C#m()", "public", &[])]);
    let new = snapshot(vec![container("public"), method("p.C#m()", "public", &[])]);
    assert!(run(&MethodDeclarationRemoved, &old, &new).is_empty());
}

#[test]
fn a_method_removed_from_a_non_public_class_is_not_reported() {
    let old = snapshot(vec![
        container("internal"),
        method("p.C#m()", "public", &[]),
    ]);
    let new = snapshot(vec![container("internal")]);
    assert!(run(&MethodDeclarationRemoved, &old, &new).is_empty());
}

#[test]
fn a_private_method_removed_is_not_reported() {
    let old = snapshot(vec![container("public"), method("p.C#m()", "private", &[])]);
    let new = snapshot(vec![container("public")]);
    assert!(run(&MethodDeclarationRemoved, &old, &new).is_empty());
}

#[test]
fn a_public_field_removed_is_reported() {
    let old = snapshot(vec![
        container("public"),
        sym("p.C.f", "field", "public", Some(C), &[]),
    ]);
    let new = snapshot(vec![container("public")]);
    assert_eq!(
        reported(&run(&FieldDeclarationRemoved, &old, &new)),
        ["p.C.f"]
    );
}

#[test]
fn a_constructor_removed_is_reported() {
    let old = snapshot(vec![
        container("public"),
        sym("p.C#<init>(int)", "constructor", "public", Some(C), &[]),
    ]);
    let new = snapshot(vec![container("public")]);
    assert_eq!(
        reported(&run(&ConstructorDeclarationRemoved, &old, &new)),
        ["p.C#<init>(int)"]
    );
}

#[test]
fn an_enum_constant_removed_is_reported_whatever_its_access() {
    let old = snapshot(vec![
        sym("p.E", "enum", "public", None, &[]),
        sym("p.E.A", "enum_case", "internal", Some("p.E"), &[]),
    ]);
    let new = snapshot(vec![sym("p.E", "enum", "public", None, &[])]);
    assert_eq!(reported(&run(&EnumConstantRemoved, &old, &new)), ["p.E.A"]);
}

#[test]
fn a_nested_public_type_removed_is_reported() {
    let old = snapshot(vec![
        container("public"),
        sym("p.C.N", "class", "public", Some(C), &[]),
    ]);
    let new = snapshot(vec![container("public")]);
    assert_eq!(reported(&run(&TypeNestedRemoved, &old, &new)), ["p.C.N"]);
}

#[test]
fn a_removed_method_reports_its_kind_and_name() {
    let old = snapshot(vec![container("public"), method("p.C#m()", "public", &[])]);
    let new = snapshot(vec![container("public")]);
    let found = run(&MethodDeclarationRemoved, &old, &new);
    let facts = &found[0].facts;
    assert_eq!(facts.code, Code::DeclarationRemoved);
    assert_eq!(facts.kind, "method");
    assert_eq!(facts.name, "m");
}

#[test]
fn a_removed_field_reports_its_kind_and_name() {
    let old = snapshot(vec![
        container("public"),
        sym("p.C.f", "field", "public", Some(C), &[]),
    ]);
    let new = snapshot(vec![container("public")]);
    let found = run(&FieldDeclarationRemoved, &old, &new);
    let facts = &found[0].facts;
    assert_eq!(facts.code, Code::DeclarationRemoved);
    assert_eq!(facts.kind, "field");
    assert_eq!(facts.name, "f");
}

#[test]
fn a_removed_constructor_reports_its_kind_and_name() {
    let old = snapshot(vec![
        container("public"),
        sym("p.C#<init>(int)", "constructor", "public", Some(C), &[]),
    ]);
    let new = snapshot(vec![container("public")]);
    let found = run(&ConstructorDeclarationRemoved, &old, &new);
    let facts = &found[0].facts;
    assert_eq!(facts.code, Code::DeclarationRemoved);
    assert_eq!(facts.kind, "constructor");
    assert_eq!(facts.name, "<init>");
}

#[test]
fn a_removed_enum_constant_reports_its_kind_and_name() {
    let old = snapshot(vec![
        sym("p.E", "enum", "public", None, &[]),
        sym("p.E.A", "enum_case", "public", Some("p.E"), &[]),
    ]);
    let new = snapshot(vec![sym("p.E", "enum", "public", None, &[])]);
    let found = run(&EnumConstantRemoved, &old, &new);
    let facts = &found[0].facts;
    assert_eq!(facts.code, Code::DeclarationRemoved);
    assert_eq!(facts.kind, "enum_case");
    assert_eq!(facts.name, "A");
}

#[test]
fn a_removed_nested_type_reports_its_kind_and_name() {
    let old = snapshot(vec![
        container("public"),
        sym("p.C.N", "class", "public", Some(C), &[]),
    ]);
    let new = snapshot(vec![container("public")]);
    let found = run(&TypeNestedRemoved, &old, &new);
    let facts = &found[0].facts;
    assert_eq!(facts.code, Code::DeclarationRemoved);
    assert_eq!(facts.kind, "class");
    assert_eq!(facts.name, "N");
}
