//! The keyword cases of the required-parameter rule: an optional keyword that becomes required.

use crate::rules::fixtures::*;

fn keywords(params: Vec<(&str, bool)>) -> Snapshot {
    let params = params
        .into_iter()
        .map(|(name, optional)| param(name, ModelParam::KeywordOnly, optional))
        .collect();
    snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Public,
        params,
    )])
}

#[test]
fn an_optional_keyword_made_required_is_not_a_new_parameter() {
    let (old, new) = (
        keywords(vec![("retries", true)]),
        keywords(vec![("retries", false)]),
    );
    assert!(run("PARAMETER_REQUIRED_ADDED", &old, &new).is_empty());
}

#[test]
fn an_optional_keyword_made_required_is_reported_once_as_made_required() {
    let (old, new) = (
        keywords(vec![("retries", true)]),
        keywords(vec![("retries", false)]),
    );
    let found = run("PARAMETER_REQUIRED_CHANGED", &old, &new);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].facts.code, Code::ParameterMadeRequired);
    assert_eq!(found[0].facts.parameter.as_deref(), Some("retries"));
}

#[test]
fn a_required_keyword_that_is_new_is_a_finding() {
    let (old, new) = (keywords(vec![]), keywords(vec![("retries", false)]));
    let found = run("PARAMETER_REQUIRED_ADDED", &old, &new);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].facts.code, Code::ParameterAdded);
    assert_eq!(found[0].facts.parameter.as_deref(), Some("retries"));
}

#[test]
fn a_new_required_keyword_beside_one_that_lost_its_default_is_reported_for_the_new_one_only() {
    let old = keywords(vec![("retries", true)]);
    let new = keywords(vec![("retries", false), ("limit", false)]);
    let found = run("PARAMETER_REQUIRED_ADDED", &old, &new);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].facts.parameter.as_deref(), Some("limit"));
    assert_eq!(run("PARAMETER_REQUIRED_CHANGED", &old, &new).len(), 1);
}

#[test]
fn a_keyword_that_stays_required_or_optional_is_not_a_finding() {
    for kept in [true, false] {
        let (old, new) = (
            keywords(vec![("retries", kept)]),
            keywords(vec![("retries", kept)]),
        );
        assert!(run("PARAMETER_REQUIRED_ADDED", &old, &new).is_empty());
    }
}
