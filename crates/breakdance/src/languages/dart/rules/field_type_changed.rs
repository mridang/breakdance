//! The Dart rule that the written type of a shared field or attribute changed incompatibly.

use super::prelude::*;

/// A field or attribute whose written type changes so that existing code no longer fits. A
/// writable field is read and written, so both directions must hold. A read-only property only
/// needs its readers to accept the new value.
///
/// Example: `int count` becomes `String count`. Code that reads or assigns `count` as an `int`
/// stops compiling.
pub struct FieldTypeChanged;

impl Compare for FieldTypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "FIELD_TYPE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::TypeChanged],
        message: "public {symbol} changed its type {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let dart = DartChange::of(change);
        dart.facts_of(|pair| {
            let old = DartChange::attribute_type(pair.old)?;
            let new = DartChange::attribute_type(pair.new)?;
            let type_change = TypeChange::new(old, new, dart.hierarchy());
            let breaks = if DartChange::is_read_only(pair.new) {
                type_change.breaks_readers()
            } else {
                type_change.breaks_field()
            };
            (old != new && !DartChange::spelled_alike(change, old, new) && breaks).then(|| {
                Hit::about(pair.new, format!("{old} -> {new}"))
                    .change(none_if_empty(old), none_if_empty(new))
            })
        })
    }
}

/// The written type of one side of a change, or `(none)` when the side records no type.
fn none_if_empty(text: &str) -> &str {
    if text.is_empty() { "(none)" } else { text }
}
