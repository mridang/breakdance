//! TypeScript rule tests: visibility.

use crate::rules::helpers::*;
use crate::rules::runner::*;
use breakdance::languages::typescript::rules::*;
use breakdance::model::Visibility as ModelVisibility;
use breakdance::model::*;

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
    assert_eq!(findings[0].facts.code, Code::AccessReduced);
    assert_eq!(findings[0].facts.kind, "method");
    assert_eq!(findings[0].facts.name, "get");
    assert_eq!(findings[0].facts.owner.as_deref(), Some("Store"));
    assert_eq!(findings[0].facts.before.as_deref(), Some("public"));
    assert_eq!(findings[0].facts.after.as_deref(), Some("private"));
    assert_eq!(
        findings[0].message,
        "The method get changed from public to private. Some outside code can no longer use it as before."
    );
}
