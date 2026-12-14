//! The FIELD_TYPE_CHANGED breakage rule, one of the Java rules over the IR.

use super::prelude::*;

/// Catches a public or protected field or constant of a public class whose declared type changes.
/// Example: `public int count;` becomes `public long count;`.
/// It breaks users because code that reads or assigns the field with the old type stops compiling.
/// Exceptions: fields with the same type text, and fields of a non-public container.
pub struct FieldTypeChanged;

impl Compare for FieldTypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "FIELD_TYPE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::TypeChanged],
        message: "{kind} {symbol} changed type",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.changed_members(
            &FIELDS,
            |pair| pair.type_changed(),
            |hit, pair| {
                hit.change(
                    pair.old.type_text().unwrap_or("(none)"),
                    pair.new.type_text().unwrap_or("(none)"),
                )
            },
        )
    }
}
