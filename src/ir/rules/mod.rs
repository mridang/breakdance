//! The rule registry: which rules `ir check` runs for each language. Every rule is listed here
//! and nowhere else. Each language's own rules are ported in later steps; until then every
//! language runs the shared rules below.

pub mod go;
pub mod object_removed;

use super::rule::Rule;
use object_removed::ObjectRemoved;

/// Builds the rules of one language, in the order they run.
type Factory = fn() -> Vec<Box<dyn Rule>>;

/// The rules every language runs today.
fn shared() -> Vec<Box<dyn Rule>> {
    vec![Box::new(ObjectRemoved)]
}

/// Language name to its rules. Keep this in step with `adapters::LANGUAGES`.
const REGISTRY: &[(&str, Factory)] = &[
    ("dart", shared),
    ("dotnet", shared),
    ("go", go::rules),
    ("java", shared),
    ("php", shared),
    ("python", shared),
    ("ruby", shared),
    ("rust", shared),
    ("swift", shared),
    ("typescript", shared),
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
    fn every_language_without_its_own_rules_runs_object_removed_once() {
        for language in LANGUAGES.iter().filter(|l| **l != "go") {
            let rules = for_language(language).unwrap();
            let ids: Vec<&str> = rules.iter().map(|r| r.id()).collect();
            assert_eq!(ids, ["OBJECT_REMOVED"], "{language}");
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
}
