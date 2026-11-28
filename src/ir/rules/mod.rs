//! The rule registry: which rules `ir check` runs for each language. Every rule is listed here
//! and nowhere else. Every language runs the shared rules below, then its own rules.

pub mod dart;
pub mod dotnet;
pub mod go;
pub mod java;
pub mod object_removed;
pub mod php;
pub mod python;
pub mod ruby;
pub mod rust;
pub mod swift;
pub mod typescript;

use super::rule::Rule;
use object_removed::ObjectRemoved;

/// Builds the rules of one language, in the order they run.
type Factory = fn() -> Vec<Box<dyn Rule>>;

/// The rules every language runs.
fn shared() -> Vec<Box<dyn Rule>> {
    vec![Box::new(ObjectRemoved)]
}

/// The shared rules, then the PHP rules.
fn php_rules() -> Vec<Box<dyn Rule>> {
    let mut rules = shared();
    rules.extend(php::rules());
    rules
}

/// The shared rules, then the Rust rules.
fn rust_rules() -> Vec<Box<dyn Rule>> {
    let mut rules = shared();
    rules.extend(rust::rules());
    rules
}

/// Language name to its rules. Keep this in step with `adapters::LANGUAGES`.
const REGISTRY: &[(&str, Factory)] = &[
    ("dart", dart::rules),
    ("dotnet", dotnet::rules),
    ("go", go::rules),
    ("java", java::rules),
    ("php", php_rules),
    ("python", python::rules),
    ("ruby", ruby::rules),
    ("rust", rust_rules),
    ("swift", swift::rules),
    ("typescript", typescript::rules),
];

/// The rules registered for a language, or `None` when the language has no entry.
pub fn for_language(language: &str) -> Option<Vec<Box<dyn Rule>>> {
    REGISTRY
        .iter()
        .find(|(name, _)| *name == language)
        .map(|(_, make)| make())
}

/// The language names that have a registry entry.
pub fn languages() -> impl Iterator<Item = &'static str> {
    REGISTRY.iter().map(|(name, _)| *name)
}

#[cfg(test)]
mod tests {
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
            // Java opts out: its member rules follow inheritance, the shared rule does not.
            let removals = ids.iter().filter(|id| **id == "OBJECT_REMOVED").count();
            assert_eq!(removals, usize::from(*language != "java"), "{language}");
        }
    }

    #[test]
    fn go_runs_its_own_seven_rules_with_unique_ids() {
        let rules = for_language("go").unwrap();
        let ids: Vec<&str> = rules.iter().map(|r| r.id()).collect();
        assert_eq!(ids.len(), 7);
        let mut unique = ids.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), ids.len(), "{ids:?}");
    }

    #[test]
    fn php_runs_the_shared_rule_and_its_twenty_six_kinds() {
        let ids: Vec<&str> = for_language("php")
            .unwrap()
            .iter()
            .map(|r| r.id())
            .collect();
        assert_eq!(ids.len(), 27);
        assert_eq!(ids[0], "OBJECT_REMOVED");
        assert_eq!(ids[1], "ANCESTOR_REMOVED");
    }

    #[test]
    fn rust_runs_the_shared_rule_and_its_twenty_three_kinds() {
        let ids: Vec<&str> = for_language("rust")
            .unwrap()
            .iter()
            .map(|r| r.id())
            .collect();
        assert_eq!(ids.len(), 24);
        assert_eq!(ids[0], "OBJECT_REMOVED");
        assert_eq!(ids[1], "TRAIT_ADDED_SUPERTRAIT");
    }

    #[test]
    fn dart_runs_its_own_rules_with_unique_ids() {
        let rules = for_language("dart").unwrap();
        let ids: Vec<&str> = rules.iter().map(|r| r.id()).collect();
        let unique: std::collections::BTreeSet<&str> = ids.iter().copied().collect();
        assert_eq!(unique.len(), ids.len());
        assert!(ids.contains(&"OBJECT_REMOVED"));
    }
}
