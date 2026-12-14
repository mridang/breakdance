//! Rule tests for `blanket_impl_added`: each case runs the rule on two snapshots and checks its findings.

use crate::common::*;
use breakdance::ir::rule::Severity;
use serde_json::json;

#[test]
fn a_trait_gaining_a_blanket_impl_is_breaking() {
    let old = sample();
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::Shape").ext.insert(
        "blanket_implementors".into(),
        json!(["impl<T> Shape for T"]),
    );
    let found = run("BLANKET_IMPL_ADDED", &old, &new);
    assert_one(
        &found,
        "BLANKET_IMPL_ADDED",
        "sample_api::Shape",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "parent.added"),
            ("kind", "trait"),
            ("name", "Shape"),
            ("after", "impl<T> Shape for T"),
        ],
    );
}
