//! Breakage rule `TUPLE_STRUCT_FIELD_ADDED`.

use super::facts::Extension;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A public field added to a public tuple struct whose fields were all public and which is not
/// `non_exhaustive`.
///
/// Example: `pub struct Pair(pub u8)` becomes `pub struct Pair(pub u8, pub u8)`.
///
/// Why it breaks: a constructor call or a pattern written against the old fields names one field
/// too few, so it stops compiling.
///
/// Exceptions: `non_exhaustive` structs, structs with private fields, braced structs (STRUCT_FIELD_ADDED)
/// and unit structs.
pub struct TupleStructFieldAdded;

impl Compare for TupleStructFieldAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "TUPLE_STRUCT_FIELD_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::MemberAdded],
        message: "public tuple struct {symbol} gained field {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .added_members(&["struct"])
            .into_iter()
            .filter(|m| m.symbol.source_kind() == "field")
            .filter(|m| {
                let old = m.container.old;
                names_every_field(
                    old.has_modifier("non_exhaustive"),
                    old.shape().attribute("ext.has_stripped_fields") == Some("true"),
                    Extension::text(old, "struct_kind").as_deref(),
                )
            })
            .map(|m| m.hit())
            .collect()
    }
}

/// True when a constructor or pattern can name every field the tuple struct has: a tuple struct,
/// not `non_exhaustive`, with no private fields hidden from the page.
pub(crate) fn names_every_field(
    non_exhaustive: bool,
    has_stripped_fields: bool,
    struct_kind: Option<&str>,
) -> bool {
    !non_exhaustive && !has_stripped_fields && struct_kind == Some("tuple")
}

#[cfg(test)]
#[path = "tuple_struct_field_added.test.rs"]
mod tests;
