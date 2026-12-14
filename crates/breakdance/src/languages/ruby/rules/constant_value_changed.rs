//! The Ruby constant rule: a public constant whose assigned value changes.

use super::prelude::*;

/// Catches a public constant whose assigned value changes.
///
/// Example: old `MAX = 10`, new `MAX = 20` reports `public Constant Client::MAX changed value from
/// 10 to 20`.
///
/// It breaks users because code that depends on the old value (limits, defaults, flags) now behaves
/// differently. Exceptions: a constant without a value on either side is not compared, and a
/// private constant is not considered.
pub(crate) struct ConstantValueChanged;

impl Compare for ConstantValueChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "CONSTANT_VALUE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Value,
        codes: &[Code::ValueChanged],
        message: "public {kind} {symbol} changed value from {from} to {to}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        RubyChange::of(change).hits(|pair| {
            let (from, to) = (pair.old.value_text()?, pair.new.value_text()?);
            let public = pair.old.is_kind(SymbolKind::Constant) && pair.old.is_public();
            (public && from != to).then(|| RubyChange::transition(pair, from, to))
        })
    }
}
