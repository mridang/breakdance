//! The OBJECT_KIND_CHANGED rule: a public Go symbol changed what kind of declaration it is.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::taxonomy::Code;

use super::coverage::{function_became_variable, moved_behind_alias};

/// Breaking rule: a public symbol that both snapshots declare now has a different source kind.
///
/// It catches a public symbol whose source kind, such as `function`, `struct` or `interface`, is
/// different in the new snapshot from the old one.
///
/// Example: `Shape` was a `struct` and is now an `interface`. The rule reports
/// `public Shape changed kind: struct -> interface`.
///
/// It breaks users because code that builds or uses the old kind of declaration no longer
/// compiles against the new one.
///
/// Exceptions: a symbol that keeps its source kind is not reported, a symbol that is not public in
/// both snapshots is ignored, and a function that became a variable holding a function with the same
/// parameters and results is not reported, since callers work as before.
pub struct ObjectKindChanged;

impl Compare for ObjectKindChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "OBJECT_KIND_CHANGED",
        severity: Severity::Breaking,
        category: Category::Kind,
        codes: &[Code::DeclarationKindChanged],
        message: "public {symbol} changed kind: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .public_pairs()
            .into_iter()
            .filter(|pair| {
                pair.source_kind_changed()
                    && !function_became_variable(*pair)
                    && !moved_behind_alias(*pair)
            })
            .map(|pair| {
                Hit::about(pair.new, pair.kind_transition())
                    .change(pair.old.source_kind(), pair.new.source_kind())
            })
            .collect()
    }
}
