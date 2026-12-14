//! ATTRIBUTE_TYPE_CHANGED: a public class or instance attribute changes its annotation.

use super::testing::{class, member, package, run};
use breakdance::languages::python::rules::attribute_type_changed::*;
use breakdance::model::{Kind, Symbol, TypeRef};

/// An attribute `pkg.C.a` of the class `pkg.C`, annotated with `ty`.
fn attribute(ty: &str) -> Symbol {
    let mut s = member("pkg.C.a", Kind::Field, "pkg.C");
    s.ty = Some(TypeRef::text(ty));
    s
}

fn with(a: Symbol) -> breakdance::model::Snapshot {
    package(vec![class("pkg.C", "pkg"), a])
}

#[test]
fn a_changed_attribute_annotation_is_one_finding() {
    let findings = run(
        &AttributeTypeChanged,
        &with(attribute("int")),
        &with(attribute("str")),
    );
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "pkg.C.a");
    assert_eq!(
        findings[0].message,
        "The type of the field a changed from int to str. Code that expects int fails."
    );
}

#[test]
fn an_attribute_annotation_widened_to_optional_gives_no_finding() {
    let findings = run(
        &AttributeTypeChanged,
        &with(attribute("int")),
        &with(attribute("Optional[int]")),
    );
    assert!(findings.is_empty());
}

#[test]
fn an_unchanged_attribute_annotation_gives_no_finding() {
    let findings = run(
        &AttributeTypeChanged,
        &with(attribute("int")),
        &with(attribute("int")),
    );
    assert!(findings.is_empty());
}

#[test]
fn a_changed_attribute_type_carries_the_old_and_new_text() {
    use breakdance::ir::taxonomy::Code;
    let findings = run(
        &AttributeTypeChanged,
        &with(attribute("int")),
        &with(attribute("str")),
    );
    assert_eq!(findings[0].facts.code, Code::TypeChanged);
    assert_eq!(findings[0].facts.before.as_deref(), Some("int"));
    assert_eq!(findings[0].facts.after.as_deref(), Some("str"));
}
