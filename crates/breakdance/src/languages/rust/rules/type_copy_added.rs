//! Breakage rule `TYPE_COPY_ADDED`.

use super::facts::WrittenType;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A public struct, enum or union started implementing `Copy`.
///
/// Example: `pub struct Point` gains `impl Copy for Point`.
///
/// Why it breaks: moves of the type become copies, which can change drop behaviour and type
/// inference in downstream code.
///
/// Exceptions: types that already implemented Copy.
pub struct TypeCopyAdded;

impl Compare for TypeCopyAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "TYPE_COPY_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::ParentAdded],
        message: "public type {symbol} now implements Copy: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["struct", "enum", "union"])
            .into_iter()
            .flat_map(|p| {
                p.gained_relations("implements", WrittenType::key)
                    .into_iter()
                    .filter(|text| WrittenType::key(text) == "Copy")
                    .map(move |text| Hit::about(p.new, text.to_string()).after(text))
            })
            .collect()
    }
}
