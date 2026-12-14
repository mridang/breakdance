//! Breakage rule `STRUCT_KIND_CHANGED`.

use super::facts::Extension;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A public unit struct becomes a struct with fields, or a tuple struct.
///
/// Example: `pub struct Marker;` becomes `pub struct Marker {}`.
///
/// Why it breaks: a unit struct is also a value, so `let m = Marker;` no longer compiles once it
/// takes braces.
pub struct StructKindChanged;

impl Compare for StructKindChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "STRUCT_KIND_CHANGED",
        severity: Severity::Breaking,
        category: Category::Kind,
        codes: &[Code::DeclarationKindChanged],
        message: "public {symbol} changed from a unit struct to {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["struct"])
            .into_iter()
            .filter(|p| {
                Extension::text(p.old, "struct_kind").as_deref() == Some("unit")
                    && Extension::text(p.new, "struct_kind").as_deref() != Some("unit")
            })
            .map(|p| {
                let kind = Extension::text(p.new, "struct_kind").unwrap_or_default();
                Hit::about(p.new, kind.clone()).change("unit", kind)
            })
            .collect()
    }
}
