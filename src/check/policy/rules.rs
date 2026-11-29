//! Which symbols count as internal, from the language defaults and the policy's markers.

use super::Policy;

/// How a symbol is recognised as internal: text found in annotations or at the start of a docs
/// line, or a substring of its id (Go's `/internal/` package rule).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InternalRules {
    pub text_markers: Vec<String>,
    pub id_markers: Vec<String>,
}

impl Policy {
    /// The internal rules for a language, with the policy extra markers.
    pub fn internal_rules(&self, language: &str) -> InternalRules {
        let mut rules = InternalRules::default();
        if self.section.default_internal_markers {
            let (text, ids): (&[&str], &[&str]) = match language {
                "php" | "java" | "typescript" | "dart" => (&["@internal"], &[]),
                "ruby" => (&["@internal", "@api private"], &[]),
                "rust" => (&["doc(hidden)"], &[]),
                "go" => (&[], &["/internal/"]),
                _ => (&[], &[]),
            };
            rules.text_markers = text.iter().map(|s| s.to_string()).collect();
            rules.id_markers = ids.iter().map(|s| s.to_string()).collect();
        }
        rules
            .text_markers
            .extend(self.section.internal_markers.iter().cloned());
        rules
    }
}
