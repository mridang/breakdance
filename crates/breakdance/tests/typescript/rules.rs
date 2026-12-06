//! Rule-set tests for the TypeScript adapter: every rule runs and the rule ids are unique.

use breakdance::ir::rule::Severity;
use breakdance::languages::typescript::rules::rules;
use breakdance::model::*;
use helpers::*;
use runner::*;
use std::collections::HashSet;
mod abstracts;
mod bases;
mod enums;
mod helpers;
mod interfaces;
mod internal;
mod object_literal;
mod parameter_defaults;
mod parameter_types;
mod parameters;
mod properties;
mod protected;
mod removal;
mod returns;
mod runner;
mod statics;
mod type_aliases;
mod values;
mod visibility;

#[test]
fn identical_snapshots_give_no_findings_from_any_rule() {
    let snap = snapshot(vec![
        class("Store"),
        member(Some("Store"), "get", Kind::Method),
        callable(
            Some("Store"),
            "put",
            &[("key", "string", false)],
            Some("void"),
        ),
    ]);
    for rule in rules() {
        assert!(run(rule.as_ref(), &snap, &snap).is_empty(), "{}", rule.id());
    }
}

#[test]
fn identical_overloads_give_no_findings_from_any_rule() {
    let snap = snapshot(vec![
        class("Store"),
        callable(
            Some("Store"),
            "put",
            &[("key", "string", false)],
            Some("void"),
        ),
        callable(
            Some("Store"),
            "put",
            &[("key", "number", false), ("value", "string", false)],
            Some("void"),
        ),
    ]);
    for rule in rules() {
        assert!(run(rule.as_ref(), &snap, &snap).is_empty(), "{}", rule.id());
    }
}

#[test]
fn every_rule_is_a_breaking_rule_with_a_unique_id() {
    let rules = rules();
    let ids: HashSet<&str> = rules.iter().map(|r| r.id()).collect();
    assert_eq!(ids.len(), rules.len());
    assert!(rules.iter().all(|r| r.severity() == Severity::Breaking));
}
