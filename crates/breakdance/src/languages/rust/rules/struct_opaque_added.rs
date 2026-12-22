//! Breakage rule `STRUCT_OPAQUE_ADDED`.

use super::object_declaration_removed::ObjectDeclarationRemoved;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A new public struct with private fields and no `non_exhaustive`. Reported for review.
///
/// Example: `pub struct Handle { inner: u8 }` is added.
///
/// Why review: the struct is opaque today, but a maintainer may later expose a field, so a person
/// should confirm it is intended without `non_exhaustive`.
///
/// Exceptions: structs marked `non_exhaustive`, and an item that only moved into a submodule and is re-exported at its old path.
pub struct StructOpaqueAdded;

impl Compare for StructOpaqueAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "STRUCT_OPAQUE_ADDED",
        severity: Severity::Review,
        category: Category::Added,
        codes: &[Code::DeclarationAdded],
        message: "public struct {symbol} was added with private fields and without non_exhaustive",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        ObjectDeclarationRemoved::added(change, &["struct"])
            .into_iter()
            .filter(|s| {
                !s.has_modifier("non_exhaustive")
                    && s.shape().attribute("ext.has_stripped_fields") == Some("true")
            })
            .map(Hit::named)
            .collect()
    }
}
