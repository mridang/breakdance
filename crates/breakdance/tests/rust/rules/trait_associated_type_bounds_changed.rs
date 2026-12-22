//! Rule tests for `trait_associated_type_bounds_changed`: each case reads the rustdoc pages of the
//! `changes` fixture crate before and after a change and checks the rule's findings.

use crate::common::*;
use breakdance::ir::rule::Severity;

#[test]
fn a_stricter_bound_on_an_associated_type_is_breaking() {
    let findings = changes();
    let hits = found(
        &findings,
        "TRAIT_ASSOCIATED_TYPE_BOUNDS_CHANGED",
        "fx::AssocBound::T",
    );
    assert_eq!(hits.len(), 1, "{findings:?}");
    assert_eq!(hits[0].severity, Severity::Breaking);
    assert_facts(
        hits[0],
        &[
            ("change", "type.changed"),
            ("kind", "type_alias"),
            ("name", "T"),
            ("before", "Clone"),
            ("after", "Copy"),
        ],
    );
}
