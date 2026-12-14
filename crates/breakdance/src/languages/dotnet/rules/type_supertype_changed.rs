//! The review rule for a type whose base type or implemented interfaces change.

use super::facts::api::Api;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::taxonomy::Code;

/// Flags a type whose base type or list of interfaces changes.
///
/// Old: `class Client : Base`. New: `class Client : Base, IDisposable`.
///
/// Why it needs review: a new interface may add members that implementers must provide (those are
/// caught by `INTERFACE_MEMBER_ADDED`), and a removed one breaks code that relies on the
/// conversion.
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
        change.changed_pairs(|pair| pair.supertypes_changed())
    }
}
