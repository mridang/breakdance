//! Rule tests for `blanket_impl_removed`: each case runs the rule on two snapshots and checks its findings.

use crate::common::*;
use breakdance::ir::rule::Severity;
use serde_json::json;

#[test]
fn a_trait_losing_a_blanket_impl_is_breaking() {
    let mut old = sample();
    symbol_mut(&mut old, "sample_api::Shape").ext.insert(
        "blanket_implementors".into(),
        json!(["impl<T> Shape for T"]),
    );
    let new = sample();
    let found = run("BLANKET_IMPL_REMOVED", &old, &new);
    assert_one(
        &found,
        "BLANKET_IMPL_REMOVED",
        "sample_api::Shape",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "parent.removed"),
            ("kind", "trait"),
            ("name", "Shape"),
            ("before", "impl<T> Shape for T"),
        ],
    );
}
