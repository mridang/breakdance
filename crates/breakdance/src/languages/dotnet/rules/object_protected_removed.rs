//! The breakage rule for a protected type, member or constructor that a new version removes.

use super::facts::api::Api;
use super::facts::member::Member;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::taxonomy::Code;

/// Catches a protected member, type or constructor that the old version had and the new one lacks.
///
/// Old: `protected void Reset()` on a non-sealed `Client`. New: `Reset` is deleted.
///
/// Why it breaks users: a subclass that overrides or calls the member no longer compiles, and
/// an override in a subclass no longer matches anything.
///
/// Exceptions: members hidden with `EditorBrowsable(Never)` or internal, and an overload that
/// stays callable on the new side with optional parameters added at the end.
pub struct ObjectProtectedRemoved;

impl Compare for ObjectProtectedRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "OBJECT_PROTECTED_REMOVED",
        severity: Severity::Breaking,
        category: Category::Removed,
        codes: &[Code::DeclarationRemoved],
        message: "protected {kind} {symbol} was removed",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.removed(Symbol::is_protected_api)
    }
}
