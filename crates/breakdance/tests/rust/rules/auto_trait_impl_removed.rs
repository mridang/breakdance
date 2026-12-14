//! Rule tests for `auto_trait_impl_removed`: each case runs the rule on two snapshots and checks its findings.

use crate::common::*;
use breakdance::ir::rule::Severity;
use serde_json::json;

#[test]
fn a_type_gaining_a_negative_auto_trait_impl_is_breaking() {
    let old = sample();
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::shapes::Point")
        .ext
        .insert("auto_traits_negative".into(), json!(["Send"]));
    let found = run("AUTO_TRAIT_IMPL_REMOVED", &old, &new);
    assert_one(
        &found,
        "AUTO_TRAIT_IMPL_REMOVED",
        "sample_api::shapes::Point",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "parent.removed"),
            ("kind", "struct"),
            ("name", "Point"),
            ("before", "Send"),
        ],
    );
}
