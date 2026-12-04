//! OBJECT_VISIBILITY_NARROWED: a public member becomes protected or private.

use super::prelude::*;

/// OBJECT_VISIBILITY_NARROWED: a public member becomes protected or private.
///
/// Example: old `  greet(name: string): string` in a class, new `  private greet(name: string):
/// string`.
/// Why: callers outside the class that used the member stop compiling.
/// Exceptions: a member that stays public, and a member that is public only through an ancestor
/// that is not public on both sides.
pub struct ObjectVisibilityNarrowed;

impl Compare for ObjectVisibilityNarrowed {
    const SPEC: RuleSpec = RuleSpec {
        id: "OBJECT_VISIBILITY_NARROWED",
        severity: Severity::Breaking,
        category: Category::Narrowed,
        message: "{kind} {symbol} narrowed from {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.paired_hits(|pair| {
            let detail = format!("public -> {}", pair.new.visibility_word());
            (!pair.new.is_declared_public()).then(|| pair.new.hit(detail))
        })
    }
}
