//! TypeScript rule tests: bases.

use crate::rules::helpers::*;
use crate::rules::runner::*;
use breakdance::languages::typescript::rules::*;
use breakdance::model::*;

#[test]
fn class_removed_base_reports_a_dropped_extends() {
    let mut child = class("Child");
    child.supertypes = vec![Supertype {
        relation: "extends".into(),
        ty: TypeRef::text("Base"),
    }];
    let old = snapshot(vec![class("Base"), child]);
    let new = snapshot(vec![class("Base"), class("Child")]);
    let findings = run(&TypeSupertypeRemoved, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "Child");
    assert_eq!(findings[0].facts.code, Code::ParentRemoved);
    assert_eq!(findings[0].facts.kind, "class");
    assert_eq!(findings[0].facts.name, "Child");
    assert_eq!(findings[0].facts.before.as_deref(), Some("Base"));
    assert_eq!(
        findings[0].message,
        "The class Child no longer extends or implements Base. Code that uses it that way fails."
    );
}
