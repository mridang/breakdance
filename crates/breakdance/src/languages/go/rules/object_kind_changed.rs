//! The OBJECT_KIND_CHANGED rule: a public Go symbol changed what kind of declaration it is.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::taxonomy::Code;

use super::coverage::moved_behind_alias;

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
/// A function that became a variable is reported too, even when the variable holds a function with
/// the same parameters and results: callers can still call it, but every other package can now
/// assign to it, and golang.org/x/exp/apidiff lists the change as incompatible.
///
/// Exceptions: a symbol that keeps its source kind is not reported, a symbol that is not public in
/// both snapshots is ignored, and a struct or interface that is now an alias of a type in another
/// package is not reported, since a type moved that way leaves every use of the old name working.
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
            .filter(|pair| pair.source_kind_changed() && !moved_behind_alias(*pair))
            .map(|pair| {
                Hit::about(pair.new, pair.kind_transition())
                    .change(pair.old.source_kind(), pair.new.source_kind())
            })
            .collect()
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "object_kind_changed.test.rs"]
mod tests;
