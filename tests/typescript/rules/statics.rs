//! TypeScript rule tests: statics.

use crate::rules::helpers::*;
use crate::rules::runner::*;
use super_ast::languages::typescript::rules::statics::*;

#[test]
fn member_became_static_reports_the_property() {
    let old = snapshot(vec![class("Point"), property("Point", "x", false, false)]);
    let mut x = property("Point", "x", false, false);
    x.modifiers.push("static".into());
    let findings = run(
        &MemberBecameStatic,
        &old,
        &snapshot(vec![class("Point"), x]),
    );
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].message, "Point.x became static");
}

#[test]
fn member_became_instance_reports_the_static_member_that_lost_static() {
    let mut x = property("Point", "x", false, false);
    x.modifiers.push("static".into());
    let old = snapshot(vec![class("Point"), x]);
    let new = snapshot(vec![class("Point"), property("Point", "x", false, false)]);
    let findings = run(&MemberBecameInstance, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].message, "Point.x became an instance member");
}
