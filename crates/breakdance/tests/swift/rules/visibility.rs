//! Visibility rules: an open member that loses `open`, or leaves the public API.

use super::snapshots::*;
use breakdance::model::Visibility;

const FETCH: &str = "DemoLib.Client.fetch()";

#[test]
fn an_open_method_becoming_public_gives_one_finding() {
    let old = with_modifiers(base(), FETCH, &["open"]);
    let new = base();
    let findings = run("OBJECT_VISIBILITY_NARROWED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "public Method DemoLib.Client.fetch() narrowed from open to public"
    );
}

#[test]
fn an_open_method_becoming_internal_is_a_removal_not_a_narrowing() {
    let old = with_modifiers(base(), FETCH, &["open"]);
    let mut new = base();
    sym(&mut new, FETCH).visibility = Visibility::Internal;
    assert!(run("OBJECT_VISIBILITY_NARROWED", &old, &new).is_empty());
    assert_eq!(run("OBJECT_DECLARATION_REMOVED", &old, &new).len(), 1);
}
