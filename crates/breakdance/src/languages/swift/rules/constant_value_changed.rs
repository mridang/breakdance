//! The raw value rule: an enum case keeps its name but its raw value changes.

use super::prelude::*;

/// CONSTANT_VALUE_CHANGED catches an enum case whose raw value changes while its name stays.
///
/// Old: `public enum Code: Int { case ok = 200 }`. New: `public enum Code: Int { case ok = 201 }`.
/// Code that stores or sends the raw value gets a different number for the same case.
///
/// It breaks users because the raw value is the persisted or wire representation of the case.
/// Exceptions: only a case with a raw value on both sides is compared, so a case that gains or
/// loses its value is not reported.
pub struct ConstantValueChanged;

impl Compare for ConstantValueChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "CONSTANT_VALUE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Value,
        codes: &[Code::ValueChanged],
        message: "public {symbol} changed its raw value from {from} to {to}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.pair_hits(|pair| {
            let (from, to) = pair.raw_value_change()?;
            pair.new.is_kind(SymbolKind::EnumMember).then(|| {
                Hit::at(pair.new)
                    .change(from, to)
                    .with("from", from)
                    .with("to", to)
            })
        })
    }
}
