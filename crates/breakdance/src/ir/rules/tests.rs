use super::*;
use crate::adapters::LANGUAGES;

#[test]
fn every_adapter_language_has_a_registry_entry() {
    for language in LANGUAGES {
        assert!(for_language(language).is_some(), "{language} has no rules");
    }
    assert_eq!(languages().count(), LANGUAGES.len());
}

#[test]
fn an_unknown_language_has_no_rules() {
    assert!(for_language("cobol").is_none());
}

#[test]
fn every_language_has_unique_rule_ids_and_the_shared_removal_rule_unless_it_opts_out() {
    for language in LANGUAGES {
        let rules = for_language(language).unwrap();
        let ids: Vec<&str> = rules.iter().map(|r| r.id()).collect();
        let mut unique = ids.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), ids.len(), "{language}: {ids:?}");
        let removals = ids
            .iter()
            .filter(|id| **id == "OBJECT_DECLARATION_REMOVED")
            .count();
        assert_eq!(removals, usize::from(*language != "java"), "{language}");
    }
}

#[test]
fn go_runs_its_own_thirteen_rules_with_unique_ids() {
    let rules = for_language("go").unwrap();
    let ids: Vec<&str> = rules.iter().map(|r| r.id()).collect();
    assert_eq!(ids.len(), 13);
    let mut unique = ids.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), ids.len(), "{ids:?}");
}

#[test]
fn php_runs_the_shared_rule_and_its_kinds() {
    let ids: Vec<&str> = for_language("php")
        .unwrap()
        .iter()
        .map(|r| r.id())
        .collect();
    assert_eq!(ids.len(), 40);
    assert_eq!(ids[0], "OBJECT_DECLARATION_REMOVED");
    assert_eq!(ids[1], "TYPE_SUPERTYPE_REMOVED");
}

#[test]
fn rust_runs_the_shared_rule_and_its_kinds() {
    let ids: Vec<&str> = for_language("rust")
        .unwrap()
        .iter()
        .map(|r| r.id())
        .collect();
    assert_eq!(ids.len(), 54);
    assert_eq!(ids[0], "OBJECT_DECLARATION_REMOVED");
    assert_eq!(ids[1], "TRAIT_SUPERTRAIT_ADDED");
}

#[test]
fn dart_runs_its_own_rules_with_unique_ids() {
    let rules = for_language("dart").unwrap();
    let ids: Vec<&str> = rules.iter().map(|r| r.id()).collect();
    let unique: std::collections::BTreeSet<&str> = ids.iter().copied().collect();
    assert_eq!(unique.len(), ids.len());
    assert!(ids.contains(&"OBJECT_DECLARATION_REMOVED"));
}
