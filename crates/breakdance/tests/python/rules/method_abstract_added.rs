//! METHOD_ABSTRACT_ADDED: a concrete method of an ABC or a Protocol gains `@abstractmethod`.

use super::snapshots::base;
use super::testing::{class, member, package, run};
use breakdance::languages::python::rules::method_abstract_added::*;
use breakdance::model::{Kind, Symbol};

/// The class `pkg.C` with the given bases, holding the method `pkg.C.m` with the given modifiers.
fn with(bases: &[&str], modifiers: &[&str]) -> breakdance::model::Snapshot {
    let mut c = class("pkg.C", "pkg");
    c.supertypes = bases.iter().map(|b| base(b)).collect();
    let mut m: Symbol = member("pkg.C.m", Kind::Method, "pkg.C");
    m.modifiers = modifiers.iter().map(|x| x.to_string()).collect();
    package(vec![c, m])
}

#[test]
fn a_concrete_method_of_an_abc_that_becomes_abstract_is_one_finding() {
    let findings = run(
        &MethodAbstractAdded,
        &with(&["ABC"], &[]),
        &with(&["ABC"], &["abstract"]),
    );
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "pkg.C.m");
    assert_eq!(
        findings[0].message,
        "The method m is now abstract. Code that creates or calls it directly fails, and subclasses must implement it."
    );
}

#[test]
fn a_method_of_a_plain_class_that_becomes_abstract_gives_no_finding() {
    let findings = run(
        &MethodAbstractAdded,
        &with(&[], &[]),
        &with(&[], &["abstract"]),
    );
    assert!(findings.is_empty());
}

#[test]
fn a_method_already_abstract_gives_no_finding() {
    let findings = run(
        &MethodAbstractAdded,
        &with(&["ABC"], &["abstract"]),
        &with(&["ABC"], &["abstract"]),
    );
    assert!(findings.is_empty());
}

#[test]
fn an_abstract_method_finding_names_the_abstract_modifier() {
    use breakdance::ir::taxonomy::Code;
    let findings = run(
        &MethodAbstractAdded,
        &with(&["ABC"], &[]),
        &with(&["ABC"], &["abstract"]),
    );
    assert_eq!(findings[0].facts.code, Code::ModifierAdded);
    assert_eq!(findings[0].facts.modifier.as_deref(), Some("abstract"));
    assert_eq!(findings[0].facts.name, "m");
    assert_eq!(findings[0].facts.kind, "method");
}
