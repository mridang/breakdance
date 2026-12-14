//! The breakage rule for a callable member added to a type that other code implements or inherits.

use super::facts::api::Api;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::taxonomy::Code;

/// Catches a new callable member on an existing interface, or an abstract member on an existing
/// base type.
///
/// Old: `public interface ITransport { Task Send(); }`. New: the same interface also declares
/// `Task Close();`.
///
/// Why it breaks users: every class that implements `ITransport` now misses `Close` and no longer
/// compiles. An added abstract member in a base class breaks its subclasses in the same way.
///
/// Exceptions: a new type (its parent is not API on the old side), a static member, a member
/// with a default implementation (`default` in an interface), and a member that is not API.
pub struct InterfaceMemberAdded;

impl Compare for InterfaceMemberAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "INTERFACE_MEMBER_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::MemberRequirementAdded],
        message: "{kind} {symbol} was added to a type that others implement or inherit",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.added_obligations()
    }
}
