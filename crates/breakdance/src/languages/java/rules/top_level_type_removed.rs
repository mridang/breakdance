//! The TOP_LEVEL_TYPE_REMOVED breakage rule, one of the Java rules over the IR.

use super::prelude::*;

/// Catches a public top-level class, interface, enum or annotation type that the new snapshot no
/// longer declares under the same qualified name.
/// Example: `public class Gone {}` in package `p` is deleted, so `p.Gone` no longer exists.
/// It breaks users because every import or reference to `p.Gone` stops compiling.
/// Exceptions: nested types, which TYPE_NESTED_REMOVED reports, and package-private top-level
/// types, which are not part of the API.
pub struct TopLevelTypeRemoved;

impl Compare for TopLevelTypeRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "TOP_LEVEL_TYPE_REMOVED",
        severity: Severity::Breaking,
        category: Category::Removed,
        codes: &[Code::DeclarationRemoved],
        message: "public {kind} {symbol} was removed",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let old = change.base().public_symbols();
        let found = old.filter(|old| {
            old.is_type() && old.parent().is_none() && !change.head().declares(old.qualified())
        });
        found.map(Hit::at).collect()
    }
}
