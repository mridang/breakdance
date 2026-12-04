//! Rule tests for `trait_associated_const_added`: each case runs the rule on two snapshots and
//! checks its findings.

use crate::common::*;
use super_ast::ir::rule::Severity;

#[test]
fn an_associated_constant_without_default_added_to_a_trait_is_breaking() {
    let old = sample();
    let mut new = old.clone();
    add_like(
        &mut new,
        "sample_api::Shape::N",
        "sample_api::Shape::K",
        "sample_api::Shape",
    );
    symbol_mut(&mut new, "sample_api::Shape::K").value = None;
    let found = run("TRAIT_ASSOCIATED_CONST_ADDED", &old, &new);
    assert_one(
        &found,
        "TRAIT_ASSOCIATED_CONST_ADDED",
        "sample_api::Shape",
        Severity::Breaking,
    );
}
