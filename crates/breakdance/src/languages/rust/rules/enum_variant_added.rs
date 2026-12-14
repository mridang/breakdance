//! Breakage rule `ENUM_VARIANT_ADDED`.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A variant was added to a public enum that is exhaustive on both sides.
///
/// Example: `enum Repr { A, B }` gains a variant `C`.
///
/// Why it breaks: a `match` on the enum without a wildcard arm no longer covers every variant.
///
/// Exceptions: enums marked `non_exhaustive` on either side, and enums whose old snapshot omitted
/// variants.
pub struct EnumVariantAdded;

impl Compare for EnumVariantAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "ENUM_VARIANT_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::MemberAdded],
        message: "public enum {symbol} gained variant {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .added_members(&["enum"])
            .into_iter()
            .filter(|m| {
                let (old, new) = (m.container.old, m.container.new);
                m.symbol.source_kind() == "enum_case"
                    && !old.has_modifier("non_exhaustive")
                    && !new.has_modifier("non_exhaustive")
                    && old.shape().attribute("ext.has_stripped_variants") != Some("true")
            })
            .map(|m| m.hit())
            .collect()
    }
}
