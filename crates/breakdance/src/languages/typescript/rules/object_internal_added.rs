//! OBJECT_INTERNAL_ADDED: a public or protected member, or a public type, is newly marked
//! `@internal`.

use super::prelude::*;

/// OBJECT_INTERNAL_ADDED: a public or protected member, or a public type, is newly marked
/// `@internal`.
///
/// Example: a method whose documentation gains `@internal`.
/// Why: TypeScript's `stripInternal` removes such declarations from the published `.d.ts`, so
/// every consumer that used the symbol stops compiling.
/// Exceptions: a symbol that was already `@internal` is not reported again, and a symbol that is
/// not API on the old side is not compared.
pub struct ObjectInternalAdded;

impl Compare for ObjectInternalAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "OBJECT_INTERNAL_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::AccessReduced],
        message: "{kind} {symbol} is now marked {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.paired_hits(|pair| {
            let marked = !pair.old.is_internal() && pair.new.is_internal();
            marked.then(|| {
                pair.new
                    .hit("@internal")
                    .change(pair.old.visibility_word(), "internal")
            })
        })
    }
}
