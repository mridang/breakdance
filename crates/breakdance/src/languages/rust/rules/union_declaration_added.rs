//! Breakage rule `UNION_DECLARATION_ADDED`.

use super::object_declaration_removed::ObjectDeclarationRemoved;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A new public union. Reported for review.
///
/// Example: `pub union Bits { a: u32, b: f32 }` is added.
///
/// Why review: it is new public surface that downstream code may collide with, and reading its
/// fields is unsafe.
///
/// Exceptions: unions that are not public on both sides, and an item that only moved into a submodule and is re-exported at its old path.
pub struct UnionDeclarationAdded;

impl Compare for UnionDeclarationAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "UNION_DECLARATION_ADDED",
        severity: Severity::Review,
        category: Category::Added,
        codes: &[Code::DeclarationAdded],
        message: "public union {symbol} was added",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        ObjectDeclarationRemoved::added(change, &["union"])
            .into_iter()
            .map(Hit::named)
            .collect()
    }
}
