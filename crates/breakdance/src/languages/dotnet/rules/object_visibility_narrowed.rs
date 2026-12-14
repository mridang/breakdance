//! The breakage rule for a public or protected member that becomes less visible.

use super::facts::api::Api;
use super::facts::member::Member;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::taxonomy::Code;

/// Catches a public or protected member whose visibility drops on the new side.
///
/// Old: `public void Fetch()`. New: `internal void Fetch()`.
///
/// Why it breaks users: callers outside the assembly can no longer reach the member.
///
/// Exceptions: members that were not API on the old side, such as internal or hidden ones.
pub struct ObjectVisibilityNarrowed;

impl Compare for ObjectVisibilityNarrowed {
    const SPEC: RuleSpec = RuleSpec {
        id: "OBJECT_VISIBILITY_NARROWED",
        severity: Severity::Breaking,
        category: Category::Narrowed,
        codes: &[Code::AccessReduced],
        message: "{kind} {symbol} was narrowed to {visibility}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .api_pairs()
            .into_iter()
            .filter_map(|pair| {
                let (before, after) = (pair.old.reach()?, pair.new.reach()?);
                after.is_narrower_than(before).then(|| {
                    Hit::at(pair.new)
                        .with("visibility", after.word())
                        .change(before.word(), after.word())
                })
            })
            .collect()
    }
}
