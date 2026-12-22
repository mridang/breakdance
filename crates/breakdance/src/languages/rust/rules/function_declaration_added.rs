//! Breakage rule `FUNCTION_DECLARATION_ADDED`.

use super::object_declaration_removed::ObjectDeclarationRemoved;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A new public free function at the package root. Reported for review.
///
/// Example: `pub fn parse()` is added to the crate root.
///
/// Why review: a new name can collide with a glob import in a downstream crate.
///
/// Exceptions: functions inside modules, which are not package-root functions, and a function that
/// only moved, as when its module is renamed and the old module name is kept as a re-export.
pub struct FunctionDeclarationAdded;

impl Compare for FunctionDeclarationAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "FUNCTION_DECLARATION_ADDED",
        severity: Severity::Review,
        category: Category::Added,
        codes: &[Code::DeclarationAdded],
        message: "public function {symbol} was added",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        ObjectDeclarationRemoved::added(change, &["function"])
            .into_iter()
            .filter(|s| {
                s.parent()
                    .and_then(|parent| change.head().get(parent))
                    .is_some_and(|parent| parent.source_kind() == "package")
            })
            .map(Hit::named)
            .collect()
    }
}
