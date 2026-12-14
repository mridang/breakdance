//! Breakage rule `OBJECT_KIND_CHANGED`.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A public struct, enum, union or trait changed to another of those kinds.
///
/// Example: `pub struct Repr` becomes `pub enum Repr`.
///
/// Why it breaks: every use of the old kind, such as constructors, patterns and impls, breaks.
///
/// Exceptions: symbols that are not public on both sides, and kinds outside the four above.
pub struct ObjectKindChanged;

impl Compare for ObjectKindChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "OBJECT_KIND_CHANGED",
        severity: Severity::Breaking,
        category: Category::Kind,
        codes: &[Code::DeclarationKindChanged],
        message: "public type {symbol} changed kind to {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let kinds = ["struct", "enum", "union", "trait"];
        change
            .pairs(&kinds)
            .into_iter()
            .filter(|p| p.source_kind_changed() && kinds.contains(&p.new.source_kind()))
            .map(|p| {
                Hit::about(p.new, p.new.source_kind().to_string())
                    .change(p.old.source_kind(), p.new.source_kind())
            })
            .collect()
    }
}
