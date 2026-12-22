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

#[test]
fn a_result_that_only_got_stricter_is_not_reported() {
    let findings = compat();
    for symbol in ["cx::narrow_lifetime", "cx::opaque_range"] {
        assert!(
            !findings.iter().any(|f| f.symbol == symbol),
            "{symbol}: {findings:?}"
        );
    }
}

#[test]
fn an_impl_trait_that_becomes_a_type_without_its_trait_is_breaking() {
    let findings = compat();
    let found = found(&findings, "RETURN_TYPE_CHANGED", "cx::opaque_vec");
    assert_eq!(found.len(), 1, "{findings:?}");
    assert_eq!(found[0].severity, Severity::Breaking);
    assert_eq!(
        found[0].message,
        "The function opaque_vec now returns Vec<u32>, not impl Iterator<Item = u32>. Code that expects impl Iterator<Item = u32> fails."
    );
}

#[test]
fn a_result_that_loses_its_static_lifetime_is_still_breaking() {
    let findings = compat();
    assert_eq!(
        found(&findings, "RETURN_TYPE_CHANGED", "cx::widen_lifetime").len(),
        1
    );
}

#[test]
fn a_result_of_a_trait_method_that_is_narrowed_is_still_breaking() {
    let reported = reported(&compat(), "RETURN_TYPE_CHANGED");
    assert!(
        reported.iter().any(|s| s.ends_with("Named::label")),
        "{reported:?}"
    );
}

#[test]
fn a_boxed_trait_object_that_spells_its_static_bound_is_not_reported() {
    let findings = compat();
    assert!(
        found(&findings, "RETURN_TYPE_CHANGED", "cx::boxed").is_empty(),
        "{findings:?}"
    );
    assert!(
        found(&findings, "API_CHANGED", "cx::boxed").is_empty(),
        "{findings:?}"
    );
}

#[test]
fn a_boxed_trait_object_that_becomes_another_one_is_still_breaking() {
    let findings = compat();
    let found = found(&findings, "RETURN_TYPE_CHANGED", "cx::boxed_other");
    assert_eq!(found.len(), 1, "{findings:?}");
    assert_eq!(found[0].severity, Severity::Breaking);
}

#[test]
fn a_constructor_that_returns_self_instead_of_its_type_is_not_reported() {
    let findings = compat();
    assert!(
        found(&findings, "RETURN_TYPE_CHANGED", "cx::Ctor::new").is_empty(),
        "{findings:?}"
    );
    assert!(
        found(&findings, "API_CHANGED", "cx::Ctor::new").is_empty(),
        "{findings:?}"
    );
}

#[test]
fn a_method_that_returns_self_instead_of_another_type_is_still_breaking() {
    let findings = compat();
    let found = found(&findings, "RETURN_TYPE_CHANGED", "cx::Maker::make");
    assert_eq!(found.len(), 1, "{findings:?}");
    assert_eq!(found[0].severity, Severity::Breaking);
}
