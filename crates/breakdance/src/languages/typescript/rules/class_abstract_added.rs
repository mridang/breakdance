//! CLASS_ABSTRACT_ADDED: a class gains `abstract`.

use super::prelude::*;

/// CLASS_ABSTRACT_ADDED: a class gains `abstract`.
///
/// Example: old `export class Client {}`, new `export abstract class Client {}`.
/// Why: `new Client()` stops compiling.
/// Exceptions: a class that was already abstract.
pub struct ClassAbstractAdded;

impl Compare for ClassAbstractAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "CLASS_ABSTRACT_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "{symbol} became abstract",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.grouped_hits(|pair| {
            (pair.both_are(Group::Class) && pair.gained(Modifier::Abstract))
                .then(|| pair.new.hit("").modifier("abstract"))
        })
    }
}
