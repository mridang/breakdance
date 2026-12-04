//! TypeScript rule tests: visibility.

use crate::rules::helpers::*;
use crate::rules::runner::*;
use super_ast::languages::typescript::rules::visibility::*;
use super_ast::model::Visibility as ModelVisibility;
use super_ast::model::*;

#[test]
fn visibility_narrowed_reports_a_public_member_made_private() {
    let mut private = member(Some("Store"), "get", Kind::Method);
    private.visibility = ModelVisibility::Private;
    let old = snapshot(vec![
        class("Store"),
        member(Some("Store"), "get", Kind::Method),
    ]);
    let new = snapshot(vec![class("Store"), private]);
    let findings = run(&ObjectVisibilityNarrowed, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "Store.get");
    assert_eq!(
        findings[0].message,
        "Method Store.get narrowed from public -> private"
    );
}
