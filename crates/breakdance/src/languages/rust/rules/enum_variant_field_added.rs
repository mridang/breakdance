//! Breakage rule `ENUM_VARIANT_FIELD_ADDED`.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A field was added to a public variant of an enum, and the variant is exhaustive.
///
/// Example: `Shape::Circle { r: f64 }` becomes `Shape::Circle { r: f64, x: f64 }`, or
/// `Shape::Pair(u8)` becomes `Shape::Pair(u8, u8)`.
///
/// Why it breaks: every construction and pattern of the variant must now name the new field.
///
/// Exceptions: variants that are `#[non_exhaustive]` on the new side, whose fields may grow, and
/// fields the old variant already had.
pub struct EnumVariantFieldAdded;

impl Compare for EnumVariantFieldAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "ENUM_VARIANT_FIELD_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::MemberAdded],
        message: "public variant {symbol} gained field {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .added_members(&["enum_case"])
            .into_iter()
            .filter(|m| m.symbol.source_kind() == "field")
            .filter(|m| !m.container.new.has_modifier("non_exhaustive"))
            .map(|m| m.hit())
            .collect()
    }
}
