//! PROPERTY_TYPE_CHANGED: a property's declared type text changed.

use super::prelude::*;

/// PROPERTY_TYPE_CHANGED: a property's declared type text changed.
///
/// Example: old `count: number;`, new `count: string;`.
/// Why: reads and writes that used the old type stop compiling.
/// Exceptions: a property that declares no type on one side is not compared, and a generic
/// reference that gains the default argument its alias declares, `Matcher` to `Matcher<string>`
/// for `Matcher<T = string>`, names the same type.
pub struct PropertyTypeChanged;

impl Compare for PropertyTypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PROPERTY_TYPE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::TypeChanged],
        message: "{symbol} property type changed: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.grouped_hits(|pair| {
            pair.changed_type_texts(Symbol::type_text)
                .filter(|_| pair.both_are(Group::Property))
                .map(|(old, new)| pair.new.hit(format!("{old} -> {new}")).change(old, new))
        })
    }
}
