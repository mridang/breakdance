//! OBJECT_KIND_CHANGED: the same path changes group, for example a class becomes an interface.

use super::prelude::*;

/// OBJECT_KIND_CHANGED: the same path changes group, for example a class becomes an interface.
///
/// Example: old `export class Client {}`, new `export interface Client {}`.
/// Why: `new Client()` and `value.method` stop compiling when the name changes what it is.
/// Exceptions: a change between two kinds in the same group, such as a method and a function.
pub struct ObjectKindChanged;

impl Compare for ObjectKindChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "OBJECT_KIND_CHANGED",
        severity: Severity::Breaking,
        category: Category::Kind,
        codes: &[Code::DeclarationKindChanged],
        message: "{symbol} changed from {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.grouped_hits(|pair| {
            pair.changed_group_texts()
                .map(|(old, new)| pair.new.hit(format!("{old} -> {new}")).change(old, new))
        })
    }
}
