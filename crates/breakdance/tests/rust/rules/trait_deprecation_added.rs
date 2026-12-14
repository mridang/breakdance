//! Rule tests for `trait_marked_deprecated`: each case runs the rule on two snapshots and checks
//! its findings.

use crate::common::*;
use breakdance::ir::rule::Severity;

#[test]
fn a_newly_deprecated_trait_is_reported_for_review() {
    let old = sample();
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::Shape").deprecated = deprecated();
    let found = run("TRAIT_DEPRECATION_ADDED", &old, &new);
    assert_one(
        &found,
        "TRAIT_DEPRECATION_ADDED",
        "sample_api::Shape",
        Severity::Review,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "declaration.deprecated"),
            ("kind", "trait"),
            ("name", "Shape"),
        ],
    );
}
