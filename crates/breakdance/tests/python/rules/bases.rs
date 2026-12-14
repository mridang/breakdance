//! TYPE_SUPERTYPE_REMOVED: a class no longer inherits from a base it had before.

use super::testing::{alias, base, class, package, run};
use breakdance::languages::python::rules::type_supertype_removed::*;

fn with_base(text: &str) -> breakdance::model::Symbol {
    let mut c = class("pkg.C", "pkg");
    c.supertypes.push(base(text));
    c
}

#[test]
fn a_removed_base_is_one_finding_named_by_its_text() {
    let old = package(vec![with_base("ValueError")]);
    let new = package(vec![with_base("RuntimeError")]);
    let findings = run(&TypeSupertypeRemoved, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "pkg.C");
    assert_eq!(
        findings[0].message,
        "The class C no longer extends or implements ValueError. Code that uses it that way fails."
    );
}

#[test]
fn an_alias_to_a_different_target_is_a_removed_base() {
    let old = package(vec![
        alias("Error", "pkg", "builtins.ValueError"),
        with_base("Error"),
    ]);
    let new = package(vec![
        alias("Error", "pkg", "builtins.RuntimeError"),
        with_base("Error"),
    ]);
    let findings = run(&TypeSupertypeRemoved, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "The class C no longer extends or implements builtins.ValueError. Code that uses it that way fails."
    );
}

#[test]
fn two_aliases_of_one_target_are_the_same_base() {
    let old = package(vec![
        alias("Error", "pkg", "builtins.ValueError"),
        with_base("Error"),
    ]);
    let new = package(vec![
        alias("Other", "pkg", "builtins.ValueError"),
        with_base("Other"),
    ]);
    assert!(run(&TypeSupertypeRemoved, &old, &new).is_empty());
}

#[test]
fn an_added_base_gives_no_finding() {
    let old = package(vec![with_base("ValueError")]);
    let mut both = with_base("ValueError");
    both.supertypes.push(base("TypeError"));
    let new = package(vec![both]);
    assert!(run(&TypeSupertypeRemoved, &old, &new).is_empty());
}

#[test]
fn a_removed_base_is_the_before_value_of_a_parent_removed_finding() {
    let old = package(vec![with_base("ValueError")]);
    let new = package(vec![class("pkg.C", "pkg")]);
    let findings = run(&TypeSupertypeRemoved, &old, &new);
    let facts = &findings[0].facts;
    assert_eq!(facts.code, breakdance::ir::taxonomy::Code::ParentRemoved);
    assert_eq!(facts.before.as_deref(), Some("ValueError"));
    assert_eq!(facts.kind, "class");
    assert_eq!(facts.name, "C");
}
