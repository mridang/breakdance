//! OBJECT_VISIBILITY_NARROWED: a public member becomes protected or private, or a protected member
//! becomes private.

use super::prelude::*;

/// OBJECT_VISIBILITY_NARROWED: a public member becomes protected or private, or a protected member
/// becomes private.
///
/// Example: old `  greet(name: string): string` in a class, new `  private greet(name: string):
/// string`. Protected to private: old `  protected greet(...)`, new `  private greet(...)`.
/// Why: callers outside the class that used the member stop compiling, and so do subclasses that
/// call or override a protected member.
/// Exceptions: a member that stays public, and a member that is public only through an ancestor
/// that is not public on both sides. A protected member is compared only to private, since a
/// protected member that stays protected is still reachable by subclasses.
pub struct ObjectVisibilityNarrowed;

impl Compare for ObjectVisibilityNarrowed {
    const SPEC: RuleSpec = RuleSpec {
        id: "OBJECT_VISIBILITY_NARROWED",
        severity: Severity::Breaking,
        category: Category::Narrowed,
        codes: &[Code::AccessReduced],
        message: "{kind} {symbol} narrowed from {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.paired_hits(|pair| {
            let narrowed = if pair.old.is_declared_public() {
                (!pair.new.is_declared_public()).then(|| ("public", pair.new.visibility_word()))
            } else {
                pair.new
                    .is_declared_private()
                    .then_some(("protected", "private"))
            };
            narrowed.map(|(before, after)| {
                pair.new
                    .hit(format!("{before} -> {after}"))
                    .change(before, after)
            })
        })
    }
}
