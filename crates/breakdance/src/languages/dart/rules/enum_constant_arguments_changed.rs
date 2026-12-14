//! The Dart rule that the constructor arguments of a shared enum value change.

use super::prelude::*;

/// ENUM_CONSTANT_ARGUMENTS_CHANGED catches a shared enum value whose constructor call changes, such
/// as `low(1)` becoming `low(2)`.
///
/// Example: `enum Level { low(1) }` becomes `enum Level { low(2) }`. Code that reads `Level.low`
/// and depends on its fields now gets another value, with no change to the code that reads it.
///
/// It breaks users for the same reason CONSTANT_VALUE_CHANGED does: the written value of a constant
/// changes. Exceptions: a value that gains or loses its call is not reported, because the page
/// shows no call for a value with none.
pub struct EnumConstantArgumentsChanged;

impl Compare for EnumConstantArgumentsChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "ENUM_CONSTANT_ARGUMENTS_CHANGED",
        severity: Severity::Breaking,
        category: Category::Value,
        codes: &[Code::ValueChanged],
        message: "public {symbol} changed its constructor arguments",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        DartChange::of(change).facts_of(|pair| {
            let member = pair.new.is_kind(SymbolKind::EnumMember);
            match (pair.old.value_text(), pair.new.value_text()) {
                (Some(o), Some(n)) if member && o != n => {
                    Some(Hit::about(pair.new, "arguments".to_string()).change(o, n))
                }
                _ => None,
            }
        })
    }
}
