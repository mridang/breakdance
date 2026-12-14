//! Rule tests for `tuple_struct_field_added`: each case runs the rule on two snapshots and checks its findings.

use crate::common::*;
use breakdance::ir::rule::Severity;

#[test]
fn a_field_added_to_a_tuple_struct_is_breaking() {
    let mut old = sample();
    symbol_mut(&mut old, "sample_api::shapes::Tuple")
        .ext
        .remove("has_stripped_fields");
    let mut new = old.clone();
    add_like(
        &mut new,
        "sample_api::shapes::Point.x",
        "sample_api::shapes::Tuple::extra",
        "sample_api::shapes::Tuple",
    );
    let found = run("TUPLE_STRUCT_FIELD_ADDED", &old, &new);
    assert_one(
        &found,
        "TUPLE_STRUCT_FIELD_ADDED",
        "sample_api::shapes::Tuple",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "member.added"),
            ("kind", "field"),
            ("name", "extra"),
            ("owner", "sample_api::shapes::Tuple"),
        ],
    );
}
