//! The registry: Python rule ids match `breaking/python.txt`, and every rule is breaking and names
//! its symbol.

use super_ast::languages::python::rules::rules;

#[test]
fn registry_ids_are_the_breaking_kinds_of_breaking_txt() {
    let listed: Vec<&str> = include_str!("../../../src/ir/rules/breaking/python.txt")
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .collect();
    let ids: Vec<&str> = rules().iter().map(|r| r.id()).collect();
    assert_eq!(ids, listed);
}

#[test]
fn every_python_rule_is_breaking_and_message_names_the_symbol() {
    for rule in rules() {
        assert_eq!(rule.severity().as_str(), "breaking", "{}", rule.id());
        assert!(rule.message().contains("{symbol}"), "{}", rule.id());
    }
}
