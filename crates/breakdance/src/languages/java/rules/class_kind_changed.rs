//! The CLASS_KIND_CHANGED breakage rule, one of the Java rules over the IR.

use super::prelude::*;

/// Catches a public type whose kind changes between class, interface, enum, record and annotation type.
/// Example: `public class Shape {}` becomes `public interface Shape {}`.
/// It breaks users because code that extends, implements or instantiates the type no longer
/// compiles.
/// The members the new kind implies or drops, such as a constructor, `values()` or an enum
/// constant, and the `final` a record implies, are not reported again.
/// Exceptions: a type that keeps its kind, and a type missing from the new side, which
/// OBJECT_DECLARATION_REMOVED reports.
pub struct ClassKindChanged;

impl Compare for ClassKindChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "CLASS_KIND_CHANGED",
        severity: Severity::Breaking,
        category: Category::Kind,
        codes: &[Code::DeclarationKindChanged],
        message: "public {kind} {symbol} changed to another kind of type",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let pairs = change.public_pairs().into_iter();
        let found = pairs.filter(|pair| pair.old.changed_kind(pair.new));
        fill_pairs(found.collect(), |hit, pair| {
            hit.change(pair.old.declared_kind(), pair.new.declared_kind())
        })
    }
}
