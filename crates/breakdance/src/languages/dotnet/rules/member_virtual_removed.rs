//! The breakage rule for an API member that stops being `virtual` or `abstract`.

use super::facts::api::Api;
use super::facts::member::Member;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::taxonomy::Code;

/// Catches an API member that was `virtual` or `abstract` and is neither on the new side.
///
/// Old: `public virtual void Fetch()`. New: `public void Fetch()`.
///
/// Why it breaks users: a subclass that overrides `Fetch` no longer overrides anything, and the
/// override now fails to compile.
///
/// Exceptions: a member that stays `virtual`, `abstract` or `override`, and non-API members.
pub struct MemberVirtualRemoved;

impl Compare for MemberVirtualRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "MEMBER_VIRTUAL_REMOVED",
        severity: Severity::Breaking,
        category: Category::Removed,
        codes: &[Code::ModifierRemoved],
        message: "{kind} {symbol} is no longer virtual",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .api_pairs()
            .into_iter()
            .filter(|pair| {
                pair.old.is_overridable()
                    && !pair.new.is_overridable()
                    && !pair.new.has_modifier("override")
            })
            .map(|pair| Hit::at(pair.new).modifier("virtual"))
            .collect()
    }
}
