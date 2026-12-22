//! The Dart rule that a public symbol became private in the new snapshot.

use super::prelude::*;

/// A public symbol that keeps its name but is no longer public. In Dart, privacy is the leading
/// underscore, so renaming a symbol to `_name` narrows it. The check starts from the old public
/// set, because the shared set holds only symbols public on both sides and would miss it.
///
/// Example: `void connect()` becomes `void _connect()`. Callers that use `connect` stop compiling.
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
        let dart = DartChange::of(change);
        let narrowed = dart.old_public().into_iter().filter_map(|old| {
            let new = dart.head().get(old.qualified())?;
            let after = new.visibility().filter(|&v| v != Visibility::Public)?;
            let before = old.visibility_text().unwrap_or("(none)");
            Some(Hit::about(new, after.as_str().to_string()).change(before, after.as_str()))
        });
        Hit::distinct(narrowed.collect())
    }
}
