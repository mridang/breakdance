//! The review rule for a type whose base type or implemented interfaces change.

use super::facts::ABSENT;
use super::facts::api::Api;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::taxonomy::{Code, Impact};
use std::collections::BTreeSet;

/// Flags a type whose base type or list of interfaces changes.
///
/// Old: `class Client : Base`. New: `class Client : Base, IDisposable`.
///
/// Why it needs review: a new interface may add members that implementers must provide (those are
/// caught by `INTERFACE_MEMBER_ADDED`), and a removed one breaks code that relies on the
/// conversion.
///
/// The rule only asks for a review, so the sentence of a removed or changed supertype says to
/// review the code that uses it and not that the code fails: the interface may still come from the
/// base type that stays.
///
/// Exceptions: types whose base list is the same on both sides, including the order of the
/// interfaces.
pub struct TypeSupertypeChanged;

impl Compare for TypeSupertypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "TYPE_SUPERTYPE_CHANGED",
        severity: Severity::Review,
        category: Category::Supertype,
        codes: &[Code::ParentAdded, Code::ParentRemoved, Code::ParentChanged],
        message: "{kind} {symbol} changed its base types or interfaces",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .api_pairs()
            .into_iter()
            .filter(|pair| pair.supertypes_changed())
            .map(|pair| {
                let (old, new) = (pair.old.shape().supertypes(), pair.new.shape().supertypes());
                let gained: Vec<&str> =
                    new.difference(old).map(|(_, text)| text.as_str()).collect();
                let lost: Vec<&str> = old.difference(new).map(|(_, text)| text.as_str()).collect();
                let all = |set: &BTreeSet<(String, String)>| {
                    let each = set
                        .iter()
                        .map(|(relation, text)| format!("{relation} {text}"));
                    let each: Vec<String> = each.collect();
                    if each.is_empty() {
                        ABSENT.to_string()
                    } else {
                        each.join(", ")
                    }
                };
                let hit = Hit::at(pair.new);
                match (lost.is_empty(), gained.is_empty()) {
                    (true, _) => hit.code(Code::ParentAdded).after(gained.join(", ")),
                    (_, true) => hit
                        .code(Code::ParentRemoved)
                        .before(lost.join(", "))
                        .impact(Impact::Implementers),
                    _ => hit
                        .code(Code::ParentChanged)
                        .change(all(old), all(new))
                        .impact(Impact::Implementers),
                }
            })
            .collect()
    }
}
