//! Breakage rule `STRUCT_EXHAUSTIVE_ADDED`.

use super::object_declaration_removed::ObjectDeclarationRemoved;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A new public struct with no private fields and no `non_exhaustive`. Reported for review.
///
/// Example: `pub struct Config { pub a: u8 }` is added.
///
/// Why review: downstream code can build it with a literal, so a field added later breaks it.
///
/// Exceptions: structs marked `non_exhaustive`, and structs with stripped fields, and an item that only moved into a submodule and is re-exported at its old path.
pub struct StructExhaustiveAdded;

impl Compare for StructExhaustiveAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "STRUCT_EXHAUSTIVE_ADDED",
        severity: Severity::Review,
        category: Category::Added,
        codes: &[Code::DeclarationAdded],
        message: "public struct {symbol} was added without private fields or non_exhaustive",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        ObjectDeclarationRemoved::added(change, &["struct"])
            .into_iter()
            .filter(|s| {
                !s.has_modifier("non_exhaustive")
                    && s.shape().attribute("ext.has_stripped_fields") != Some("true")
            })
            .map(Hit::named)
            .collect()
    }
}
