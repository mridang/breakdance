//! The rule catalogue: ids, messages and silence when nothing changed.

use super::*;

#[test]
fn the_registry_has_each_rule_id_once() {
    let mut ids: Vec<&str> = rules().iter().map(|r| r.id()).collect();
    let count = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), count);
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
