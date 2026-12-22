//! The STRUCT_UNKEYED_FIELD_ADDED rule: a public Go struct gained an exported field.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::taxonomy::Code;

/// Review rule: a public struct gained an exported field, and it was built by position before.
///
/// It catches each exported field the new struct declares and the old one did not. The struct is
/// reported only when the old one had fields and all of them were exported, since then a literal
/// that lists every field by position is written outside the package, and one more field makes it
/// stop compiling. A struct with no fields, or with an unexported field, cannot be built that way
/// from another package, so nothing breaks.
///
/// Example: `Item` had `Title` and gains `Score`. The rule reports `public example.com/lib.Item
/// gained field Score`.
///
/// It is a review finding and not a breaking one: `Item{"a"}` no longer has enough values to fill
/// the struct, but the Go 1 compatibility promise excludes unkeyed literals, and
/// golang.org/x/exp/apidiff counts a added field as compatible.
///
/// Exceptions: a keyed literal is not affected, so the rule does not report a struct with an
/// unexported field, a struct with no fields, or a field that is not exported.
pub struct StructFieldAdded;

impl Compare for StructFieldAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "STRUCT_UNKEYED_FIELD_ADDED",
        severity: Severity::Review,
        category: Category::Added,
        codes: &[Code::MemberAdded],
        message: "public {symbol} gained field {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .added_members(&["struct"])
            .into_iter()
            .filter(|member| {
                member.symbol.source_kind() == "field" && is_exported(member.symbol.name())
            })
            .filter(|member| built_by_position(change, member.container.old.qualified()))
            .map(|member| member.hit())
            .collect()
    }
}

/// True when the old struct has fields and every one of them is exported.
fn built_by_position(change: &Change, container: &str) -> bool {
    let fields: Vec<_> = change
        .base()
        .children(container)
        .into_iter()
        .filter(|symbol| symbol.source_kind() == "field")
        .collect();
    !fields.is_empty() && fields.iter().all(|field| is_exported(field.name()))
}

/// Whether a Go name is exported: it starts with an upper-case letter.
fn is_exported(name: &str) -> bool {
    name.starts_with(char::is_uppercase)
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "struct_field_added.test.rs"]
mod tests;
