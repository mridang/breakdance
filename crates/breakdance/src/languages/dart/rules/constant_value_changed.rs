//! The Dart rule that the written value of a shared constant changed.

use super::prelude::*;

/// A constant whose written value changes. Code compiled against the old value now gets another
/// one.
///
/// Example: `const int limit = 10;` becomes `const int limit = 20;`. Code that depends on the
/// value, such as a switch case or a size, now behaves differently.
pub struct ConstantValueChanged;

impl Compare for ConstantValueChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "CONSTANT_VALUE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Value,
        codes: &[Code::ValueChanged],
        message: "public {symbol} changed its constant value",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        DartChange::of(change).hits(|pair| {
            let constant = pair.new.has_modifier("const") || pair.new.is_kind(SymbolKind::Constant);
            let changed = matches!(
                (pair.old.value_text(), pair.new.value_text()),
                (Some(o), Some(n)) if o != n
            );
            (constant && changed).then(|| "value".to_string())
        })
    }
}
