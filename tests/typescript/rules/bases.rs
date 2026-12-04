//! TypeScript rule tests: bases.

use crate::rules::helpers::*;
use crate::rules::runner::*;
use super_ast::languages::typescript::rules::bases::*;
use super_ast::model::*;

#[test]
fn class_removed_base_reports_a_dropped_extends() {
    let mut child = class("Child");
    child.supertypes = vec![Supertype {
        relation: "extends".into(),
        ty: TypeRef::text("Base"),
    }];
    let old = snapshot(vec![class("Base"), child]);
    let new = snapshot(vec![class("Base"), class("Child")]);
    let findings = run(&ClassRemovedBase, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "Child");
    assert_eq!(
        findings[0].message,
        "Child no longer extends or implements Base"
    );
}
