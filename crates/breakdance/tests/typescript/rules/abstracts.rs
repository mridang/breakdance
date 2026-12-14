//! TypeScript rule tests: abstracts.

use crate::rules::helpers::*;
use crate::rules::runner::*;
use breakdance::languages::typescript::rules::*;
use breakdance::model::Kind;

#[test]
fn class_became_abstract_reports_the_class() {
    let old = snapshot(vec![class("Base")]);
    let mut base = class("Base");
    base.modifiers.push("abstract".into());
    let findings = run(&ClassAbstractAdded, &old, &snapshot(vec![base]));
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "The class Base is now abstract. Code that creates or calls it directly fails, and subclasses must implement it."
    );
    assert_eq!(findings[0].facts.code, Code::ModifierAdded);
    assert_eq!(findings[0].facts.kind, "class");
    assert_eq!(findings[0].facts.name, "Base");
    assert_eq!(findings[0].facts.modifier.as_deref(), Some("abstract"));
}

#[test]
fn method_became_abstract_reports_the_method() {
    let old = client(callable(Some("Client"), "send", &[], None));
    let mut send = callable(Some("Client"), "send", &[], None);
    send.modifiers.push("abstract".into());
    let findings = run(&MethodAbstractAdded, &old, &client(send));
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "The method send is now abstract. Code that creates or calls it directly fails, and subclasses must implement it."
    );
    assert_eq!(findings[0].facts.code, Code::ModifierAdded);
    assert_eq!(findings[0].facts.kind, "method");
    assert_eq!(findings[0].facts.name, "send");
    assert_eq!(findings[0].facts.owner.as_deref(), Some("Client"));
    assert_eq!(findings[0].facts.modifier.as_deref(), Some("abstract"));
}

#[test]
fn an_abstract_member_added_to_an_abstract_class_reports_the_member() {
    let mut base = class("Plugin");
    base.modifiers.push("abstract".into());
    let old = snapshot(vec![base.clone()]);
    let mut describe = member(Some("Plugin"), "describe", Kind::Method);
    describe.modifiers.push("abstract".into());
    let findings = run(
        &ClassRequirementAdded,
        &old,
        &snapshot(vec![base, describe]),
    );
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].rule, "CLASS_REQUIREMENT_ADDED");
    assert_eq!(findings[0].facts.code, Code::MemberRequirementAdded);
    assert_eq!(findings[0].facts.kind, "method");
    assert_eq!(findings[0].facts.name, "describe");
    assert_eq!(findings[0].facts.owner.as_deref(), Some("Plugin"));
}

#[test]
fn a_concrete_member_added_to_an_abstract_class_is_not_reported() {
    let mut base = class("Plugin");
    base.modifiers.push("abstract".into());
    let old = snapshot(vec![base.clone()]);
    let describe = member(Some("Plugin"), "describe", Kind::Method);
    let findings = run(
        &ClassRequirementAdded,
        &old,
        &snapshot(vec![base, describe]),
    );
    assert!(findings.is_empty());
}
