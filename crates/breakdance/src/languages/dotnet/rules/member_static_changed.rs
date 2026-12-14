//! The breakage rule for an API member that moves between `static` and instance.

use super::facts::api::Api;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::taxonomy::Code;

/// Catches an API member that changes between `static` and instance.
///
/// Old: `public void Fetch()`. New: `public static void Fetch()`.
///
/// Why it breaks users: `client.Fetch()` no longer binds, and `Client.Fetch()` no longer binds
/// the other way round.
///
/// Exceptions: members that keep the same static-ness, and non-API members.
pub struct MemberStaticChanged;

impl Compare for MemberStaticChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "MEMBER_STATIC_CHANGED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded, Code::ModifierRemoved],
        message: "{kind} {symbol} changed between static and instance",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .api_pairs()
            .into_iter()
            .filter(|pair| pair.toggled_modifier("static"))
            .map(|pair| {
                let hit = Hit::at(pair.new).modifier("static");
                if pair.gained_modifier("static") {
                    hit.code(Code::ModifierAdded)
                } else {
                    hit.code(Code::ModifierRemoved)
                }
            })
            .collect()
    }
}
