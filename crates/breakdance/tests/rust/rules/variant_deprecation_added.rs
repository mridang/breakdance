//! Rule tests for `enum_variant_marked_deprecated`: each case runs the rule on two snapshots and
//! checks its findings.

use crate::common::*;
use breakdance::ir::rule::Severity;

#[test]
fn a_newly_deprecated_variant_is_reported_for_review() {
    let old = sample();
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::Repr::X").deprecated = deprecated();
    let found = run("VARIANT_DEPRECATION_ADDED", &old, &new);
    assert_one(
        &found,
        "VARIANT_DEPRECATION_ADDED",
        "sample_api::Repr::X",
        Severity::Review,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "declaration.deprecated"),
            ("kind", "enum_case"),
            ("name", "X"),
            ("owner", "sample_api::Repr"),
        ],
    );
}
