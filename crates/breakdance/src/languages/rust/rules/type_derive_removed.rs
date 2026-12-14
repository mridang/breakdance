//! Breakage rule `TYPE_DERIVE_REMOVED`.

use super::facts::WrittenType;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A public struct, enum or union stopped implementing a std trait that `#[derive]` writes.
///
/// Example: `#[derive(Clone)]` is removed from `pub struct Point`.
///
/// Why it breaks: callers that clone or compare the value stop compiling.
///
/// Exceptions: derivable traits the new snapshot still implements. This is a proxy: the adapter
/// reads only the `implements` relation.
pub struct TypeDeriveRemoved;

impl Compare for TypeDeriveRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "TYPE_DERIVE_REMOVED",
        severity: Severity::Breaking,
        category: Category::Removed,
        codes: &[Code::ParentRemoved],
        message: "public type {symbol} no longer implements derived trait {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["struct", "enum", "union"])
            .into_iter()
            .flat_map(|p| {
                p.lost_relations("implements", WrittenType::key)
                    .into_iter()
                    .filter(|text| WrittenType::new(text).is_derivable())
                    .map(move |text| Hit::about(p.new, text.to_string()).before(text))
            })
            .collect()
    }
}
