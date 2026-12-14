//! Breakage rule `STRUCT_FIELD_ADDED`.

use super::facts::Extension;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A public field added to a public braced struct whose fields were all public and which is not
/// `non_exhaustive`.
///
/// Example: `pub z: f64` is added to `pub struct Point { pub x: f64, pub y: f64 }`.
///
/// Why it breaks: a struct literal written against the old fields no longer names every field, so
/// it stops compiling.
///
/// Exceptions: `non_exhaustive` structs, structs with private fields, and tuple or unit structs.
pub struct StructFieldAdded;

impl Compare for StructFieldAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "STRUCT_FIELD_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::MemberAdded],
        message: "public struct {symbol} gained field {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .added_members(&["struct"])
            .into_iter()
            .filter(|m| m.symbol.source_kind() == "field")
            .filter(|m| {
                let old = m.container.old;
                literal_names_every_field(
                    old.has_modifier("non_exhaustive"),
                    old.shape().attribute("ext.has_stripped_fields") == Some("true"),
                    Extension::text(old, "struct_kind").as_deref(),
                )
            })
            .map(|m| m.hit())
            .collect()
    }
}

/// True when a struct literal can name every field the struct has: a braced struct, not
/// `non_exhaustive`, with no private fields hidden from the page.
pub(crate) fn literal_names_every_field(
    non_exhaustive: bool,
    has_stripped_fields: bool,
    struct_kind: Option<&str>,
) -> bool {
    !non_exhaustive && !has_stripped_fields && struct_kind == Some("plain")
}

#[cfg(test)]
#[path = "struct_field_added.test.rs"]
mod tests;
