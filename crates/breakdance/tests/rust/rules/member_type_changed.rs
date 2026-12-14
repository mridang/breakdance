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
