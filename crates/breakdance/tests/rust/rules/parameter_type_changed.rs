//! Rule tests for `parameter_changed_type`: each case runs the rule on two snapshots and checks its
//! findings.

use crate::common::*;
use breakdance::ir::rule::Severity;

#[test]
fn a_parameter_changing_its_type_is_breaking() {
    let mut old = sample();
    signature(&mut old, "sample_api::leaks", &[("a", "u8")], None);
    let mut new = old.clone();
    signature(&mut new, "sample_api::leaks", &[("a", "u16")], None);
    let found = run("PARAMETER_TYPE_CHANGED", &old, &new);
    assert_one(
        &found,
        "PARAMETER_TYPE_CHANGED",
        "sample_api::leaks",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "parameter.type-changed"),
            ("kind", "function"),
            ("name", "leaks"),
            ("parameter", "a"),
            ("before", "u8"),
            ("after", "u16"),
        ],
    );
}

#[test]
fn a_parameter_that_accepts_everything_it_accepted_is_not_reported() {
    let findings = compat();
    for symbol in ["cx::widen_mut", "cx::widen_send"] {
        assert!(
            !findings.iter().any(|f| f.symbol == symbol),
            "{symbol}: {findings:?}"
        );
    }
}

#[test]
fn a_parameter_that_accepts_less_than_it_accepted_is_still_breaking() {
    let findings = compat();
    let reported = reported(&findings, "PARAMETER_TYPE_CHANGED");
    assert!(
        reported.contains(&"cx::tighten_shared".to_string()),
        "{reported:?}"
    );
    assert!(
        reported.contains(&"cx::lose_send".to_string()),
        "{reported:?}"
    );
}

#[test]
fn a_parameter_of_a_trait_method_that_is_loosened_is_still_breaking() {
    let findings = compat();
    let reported = reported(&findings, "PARAMETER_TYPE_CHANGED");
    assert!(
        reported.iter().any(|s| s.ends_with("Named::set")),
        "{reported:?}"
    );
}

#[test]
fn a_parameter_that_names_its_owner_as_self_is_not_reported() {
    let findings = compat();
    assert!(
        !findings.iter().any(|f| f.symbol == "cx::SelfP::same"),
        "{findings:?}"
    );
}

#[test]
fn a_parameter_that_changes_to_another_type_is_still_reported() {
    let findings = compat();
    assert_eq!(
        found(&findings, "PARAMETER_TYPE_CHANGED", "cx::SelfP::other").len(),
        1,
        "{findings:?}"
    );
}

/// The sample crate where the free function `leaks` takes one parameter `a` of `ty`.
fn taking(ty: &str) -> breakdance::model::Snapshot {
    let mut snapshot = sample();
    signature(&mut snapshot, "sample_api::leaks", &[("a", ty)], None);
    snapshot
}

#[test]
fn a_concrete_parameter_that_becomes_an_impl_bound_is_for_review() {
    let (old, new) = (taking("Vec<i32>"), taking("impl IntoIterator<Item = i32>"));
    assert_one(
        &run("PARAMETER_TYPE_WIDENED", &old, &new),
        "PARAMETER_TYPE_WIDENED",
        "sample_api::leaks",
        Severity::Review,
    );
    assert!(run("PARAMETER_TYPE_CHANGED", &old, &new).is_empty());
}

#[test]
fn an_impl_bound_that_becomes_concrete_or_refuses_the_old_values_is_breaking() {
    let cases = [
        ("impl IntoIterator<Item = i32>", "Vec<i32>"),
        ("Vec<i32>", "impl IntoIterator<Item = String>"),
    ];
    for (before, after) in cases {
        let (old, new) = (taking(before), taking(after));
        assert!(run("PARAMETER_TYPE_WIDENED", &old, &new).is_empty());
        assert_eq!(run("PARAMETER_TYPE_CHANGED", &old, &new).len(), 1);
    }
}
