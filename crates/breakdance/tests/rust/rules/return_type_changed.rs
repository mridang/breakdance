//! Rule tests for `return_changed_type`: each case runs the rule on two snapshots and checks its
//! findings.

use crate::common::*;
use breakdance::ir::rule::Severity;

#[test]
fn a_return_type_changing_is_breaking() {
    let mut old = sample();
    signature(&mut old, "sample_api::leaks", &[], Some("u8"));
    let mut new = old.clone();
    signature(&mut new, "sample_api::leaks", &[], Some("u16"));
    let found = run("RETURN_TYPE_CHANGED", &old, &new);
    assert_one(
        &found,
        "RETURN_TYPE_CHANGED",
        "sample_api::leaks",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "return.type-changed"),
            ("kind", "function"),
            ("name", "leaks"),
            ("before", "u8"),
            ("after", "u16"),
        ],
    );
}

#[test]
fn a_function_that_gains_a_return_value_is_breaking() {
    let mut old = sample();
    signature(&mut old, "sample_api::leaks", &[], None);
    let mut new = old.clone();
    signature(&mut new, "sample_api::leaks", &[], Some("u8"));
    let found = run("RETURN_TYPE_CHANGED", &old, &new);
    assert_one(
        &found,
        "RETURN_TYPE_CHANGED",
        "sample_api::leaks",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "return.type-changed"),
            ("kind", "function"),
            ("name", "leaks"),
            ("before", "()"),
            ("after", "u8"),
        ],
    );
    assert_eq!(
        found[0].message,
        "The function leaks now returns u8, and returned nothing before. Code that calls it can fail."
    );
}

#[test]
fn a_trait_method_that_gains_a_return_value_is_breaking() {
    let mut old = sample();
    signature(&mut old, "sample_api::Shape::area", &[], None);
    let mut new = old.clone();
    signature(&mut new, "sample_api::Shape::area", &[], Some("u8"));
    let found = run("RETURN_TYPE_CHANGED", &old, &new);
    assert_one(
        &found,
        "RETURN_TYPE_CHANGED",
        "sample_api::Shape::area",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "return.type-changed"),
            ("kind", "method"),
            ("name", "area"),
            ("owner", "sample_api::Shape"),
            ("before", "()"),
            ("after", "u8"),
        ],
    );
}

#[test]
fn an_async_function_and_a_future_returning_function_with_the_same_result_are_compatible() {
    let mut old = sample();
    signature(
        &mut old,
        "sample_api::leaks",
        &[],
        Some("impl Future<Output = ()>"),
    );
    let mut new = old.clone();
    signature(&mut new, "sample_api::leaks", &[], None);
    symbol_mut(&mut new, "sample_api::leaks")
        .modifiers
        .push("async".into());
    assert!(run("RETURN_TYPE_CHANGED", &old, &new).is_empty());
}
