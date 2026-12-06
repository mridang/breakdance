//! The registry: Python rule ids are unique, and every rule is breaking and names its symbol.

use breakdance::languages::python::rules::rules;

#[test]
fn registry_ids_are_unique() {
    let mut ids: Vec<&str> = rules().iter().map(|r| r.id()).collect();
    let count = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), count);
}

#[test]
fn every_python_rule_is_breaking_and_message_names_the_symbol() {
    for rule in rules() {
        assert_eq!(rule.severity().as_str(), "breaking", "{}", rule.id());
        assert!(rule.message().contains("{symbol}"), "{}", rule.id());
    }
}
