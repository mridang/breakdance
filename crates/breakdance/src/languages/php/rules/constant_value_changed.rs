//! The PHP rule CONSTANT_VALUE_CHANGED: A public or protected constant changes its value text.

use super::prelude::*;

/// A public or protected constant changes its value text, shown as `old -> new`.
///
/// Example: `const LIMIT = 10;` becomes `const LIMIT = 20;`.
///
/// Breaks users who compiled the old value into their code or rely on it in comparisons and loops.
///
/// Exceptions: private constants are not compared.
pub struct ConstantValueChanged;

impl Compare for ConstantValueChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "CONSTANT_VALUE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Value,
        codes: &[Code::ValueChanged],
        message: "constant {symbol} changed value: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PhpChange::of(change).attribute_hits(SymbolKind::Constant, |_, (_, old), (_, new)| {
            (old != new).then(|| Graded::new(format!("{old} -> {new}")).change(old, new))
        })
    }
}
