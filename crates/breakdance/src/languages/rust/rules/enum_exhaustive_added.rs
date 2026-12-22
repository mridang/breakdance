//! Breakage rule `ENUM_EXHAUSTIVE_ADDED`.

use super::object_declaration_removed::ObjectDeclarationRemoved;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A new public enum without `non_exhaustive`. Reported for review.
///
/// Example: `pub enum Mode { Fast, Slow }` is added.
///
/// Why review: adding a variant later breaks every exhaustive match downstream.
///
/// Exceptions: enums marked `non_exhaustive`, and an item that only moved into a submodule and is re-exported at its old path.
pub struct EnumExhaustiveAdded;

impl Compare for EnumExhaustiveAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "ENUM_EXHAUSTIVE_ADDED",
        severity: Severity::Review,
        category: Category::Added,
        codes: &[Code::DeclarationAdded],
        message: "public enum {symbol} was added without non_exhaustive",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        ObjectDeclarationRemoved::added(change, &["enum"])
            .into_iter()
            .filter(|s| !s.has_modifier("non_exhaustive"))
            .map(Hit::named)
            .collect()
    }
}
