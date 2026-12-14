//! TypeScript rule tests: statics.

use crate::rules::helpers::*;
use crate::rules::runner::*;
use breakdance::languages::typescript::rules::*;

#[test]
fn member_became_static_reports_the_property() {
    let old = snapshot(vec![class("Point"), property("Point", "x", false, false)]);
    let mut x = property("Point", "x", false, false);
    x.modifiers.push("static".into());
    let findings = run(&MemberStaticAdded, &old, &snapshot(vec![class("Point"), x]));
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "The property x is now static. Code that uses it through an instance can fail."
    );
    assert_eq!(findings[0].facts.code, Code::ModifierAdded);
    assert_eq!(findings[0].facts.kind, "property");
    assert_eq!(findings[0].facts.name, "x");
    assert_eq!(findings[0].facts.owner.as_deref(), Some("Point"));
    assert_eq!(findings[0].facts.modifier.as_deref(), Some("static"));
}

#[test]
fn member_became_instance_reports_the_static_member_that_lost_static() {
    let mut x = property("Point", "x", false, false);
    x.modifiers.push("static".into());
    let old = snapshot(vec![class("Point"), x]);
    let new = snapshot(vec![class("Point"), property("Point", "x", false, false)]);
    let findings = run(&MemberStaticRemoved, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "The property x is no longer static. Code that uses it without an instance fails."
    );
    assert_eq!(findings[0].facts.code, Code::ModifierRemoved);
    assert_eq!(findings[0].facts.kind, "property");
    assert_eq!(findings[0].facts.name, "x");
    assert_eq!(findings[0].facts.owner.as_deref(), Some("Point"));
    assert_eq!(findings[0].facts.modifier.as_deref(), Some("static"));
}
