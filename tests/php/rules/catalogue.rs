//! The rule catalogue: ids, messages and silence when nothing changed.

use super::*;

/// breaking.txt lists Roave's kinds; the concept rules below are added on top of them.
#[test]
fn the_ids_are_the_kinds_of_breaking_txt_in_order() {
    let listed: Vec<&str> = include_str!("../../../src/ir/rules/breaking/php.txt")
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    let ported: Vec<&str> = rules().iter().map(|r| r.id()).collect();
    let missing: Vec<&&str> = listed.iter().filter(|id| !ported.contains(id)).collect();
    assert!(missing.is_empty(), "not ported: {missing:?}");
    let added: Vec<&str> = ported
        .iter()
        .copied()
        .filter(|id| !listed.contains(id))
        .collect();
    assert_eq!(
        added,
        [
            "METHOD_PARAMETER_ADDED",
            "METHOD_ABSTRACT_ADDED",
            "PARAMETER_DECLARATION_REMOVED",
            "PARAMETER_REQUIRED_ADDED",
            "PARAMETER_REQUIRED_CHANGED",
            "PARAMETER_DEFAULT_CHANGED",
            "PARAMETER_NAME_CHANGED",
            "NO_NAMED_ARGUMENTS_CHANGED",
            "PARAMETER_KIND_CHANGED",
            "INTERFACE_METHOD_ADDED",
            "FUNCTION_INTERNAL_ADDED",
            "FUNCTION_REMOVED",
            "PROTECTED_DECLARATION_REMOVED",
        ]
    );
}

#[test]
fn every_rule_reports_its_change_once_with_its_message() {
    for (rule, old, new, symbol, message) in scenarios() {
        let found = messages(rule, old, new);
        assert_eq!(
            found,
            vec![(symbol.to_string(), message.to_string())],
            "{rule}"
        );
    }
}

#[test]
fn every_rule_is_silent_when_nothing_changed() {
    for (rule, old, _, _, _) in scenarios() {
        assert!(run(rule, old.clone(), old).is_empty(), "{rule}");
    }
}
