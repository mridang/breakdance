//! Rule tests for `type_changed`: each case runs the rule on two snapshots and checks its findings.

use crate::common::*;
use breakdance::ir::rule::Severity;
use breakdance::model::TypeRef;

#[test]
fn a_constant_changing_its_type_is_breaking() {
    let mut old = sample();
    symbol_mut(&mut old, "sample_api::MAX").ty = Some(TypeRef::text("u8"));
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::MAX").ty = Some(TypeRef::text("u16"));
    let found = run("MEMBER_TYPE_CHANGED", &old, &new);
    assert_one(
        &found,
        "MEMBER_TYPE_CHANGED",
        "sample_api::MAX",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "type.changed"),
            ("kind", "constant"),
            ("name", "MAX"),
            ("before", "u8"),
            ("after", "u16"),
        ],
    );
}

#[test]
fn a_constant_that_writes_the_static_lifetime_of_its_reference_is_not_reported() {
    let findings = compat();
    assert!(
        !findings.iter().any(|f| f.symbol == "cx::GREET"),
        "{findings:?}"
    );
}

#[test]
fn a_constant_whose_reference_changes_its_target_is_still_reported() {
    let findings = compat();
    assert_eq!(
        found(&findings, "MEMBER_TYPE_CHANGED", "cx::GREET_BYTES").len(),
        1,
        "{findings:?}"
    );
}
