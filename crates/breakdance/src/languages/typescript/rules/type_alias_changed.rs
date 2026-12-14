//! TYPE_ALIAS_CHANGED: a type alias's aliased type text changed.

use super::prelude::*;

/// TYPE_ALIAS_CHANGED: a type alias's aliased type text changed.
///
/// Example: old `export type Phase = "verify" | "prepare";`, new `export type Phase = "verify";`.
/// Why: a widened alias breaks every reader that switches over the old members, and a narrowed
/// alias breaks every writer that still passes a removed member.
/// Exceptions: an alias that is an object literal, whose members are compared one by one, and an
/// alias that declares no type on one side.
pub struct TypeAliasChanged;

impl Compare for TypeAliasChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "TYPE_ALIAS_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::TypeChanged],
        message: "{symbol} aliased type changed: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.grouped_hits(|pair| {
            pair.changed_type_texts(Symbol::type_text)
                .filter(|_| pair.both_are(Group::TypeAlias))
                .map(|(old, new)| pair.new.hit(format!("{old} -> {new}")).change(old, new))
        })
    }
}
