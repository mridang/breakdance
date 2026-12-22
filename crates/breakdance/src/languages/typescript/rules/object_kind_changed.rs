//! OBJECT_KIND_CHANGED: the same path changes group, for example a class becomes an interface.

use super::prelude::*;

/// OBJECT_KIND_CHANGED: the same path changes group, for example a class becomes an interface.
///
/// Example: old `export class Client {}`, new `export interface Client {}`.
/// Why: `new Client()` and `value.method` stop compiling when the name changes what it is.
/// Exceptions: a change between two kinds in the same group, such as a method and a function, and
/// a type alias that becomes an object literal alias or back, which TYPE_ALIAS_CHANGED reports.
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
            let both_aliases =
                pair.old.is_kind(SymbolKind::TypeAlias) && pair.new.is_kind(SymbolKind::TypeAlias);
            pair.changed_group_texts()
                .filter(|_| !both_aliases)
                .map(|(old, new)| pair.new.hit(format!("{old} -> {new}")).change(old, new))
        })
    }
}
