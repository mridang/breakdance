//! The breakage rule for a public type, member or constructor that a new version removes.

use super::facts::api::Api;
use super::facts::member::Member;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::taxonomy::Code;

/// Catches a public member, type or constructor that the old version had and the new one lacks.
///
/// Old: `public void Fetch()` on `Client`. New: `Fetch` is deleted.
///
/// Why it breaks users: every caller that names the removed member fails to compile, and a
/// binary built against the old assembly fails at load time.
///
/// Exceptions: members hidden with `EditorBrowsable(Never)` or internal, and an overload that
/// stays callable on the new side with optional parameters added at the end.
pub struct ObjectDeclarationRemoved;

impl Compare for ObjectDeclarationRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "OBJECT_DECLARATION_REMOVED",
        severity: Severity::Breaking,
        category: Category::Removed,
        codes: &[Code::DeclarationRemoved],
        message: "public {kind} {symbol} was removed",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.removed(Symbol::is_public_api)
    }
}
