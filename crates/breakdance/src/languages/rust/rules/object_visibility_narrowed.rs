//! Breakage rule `OBJECT_VISIBILITY_NARROWED`.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;
use crate::ir::vocab::Visibility;

/// A public item became crate-visible only, from `pub` to `pub(crate)`.
///
/// Example: `pub fn load()` becomes `pub(crate) fn load()`.
///
/// Why it breaks: downstream code can no longer name or call the item.
///
/// Exceptions: items that were not public in the old snapshot.
pub struct ObjectVisibilityNarrowed;

impl Compare for ObjectVisibilityNarrowed {
    const SPEC: RuleSpec = RuleSpec {
        id: "OBJECT_VISIBILITY_NARROWED",
        severity: Severity::Breaking,
        category: Category::Narrowed,
        codes: &[Code::AccessReduced],
        message: "public {symbol} was narrowed to {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .base()
            .public_symbols()
            .filter_map(|old| change.head().get(old.qualified()))
            .filter(|new| new.visibility() == Some(Visibility::Internal))
            .map(|new| Hit::about(new, "pub(crate)".to_string()).change("pub", "pub(crate)"))
            .collect()
    }
}
