//! ENUM_MEMBER_VALUE_CHANGED: a public enum member changes its literal value.

use super::prelude::*;

/// Catches a public enum member whose literal value changes.
/// Old: `class Color(Enum): RED = 1`; new: `class Color(Enum): RED = 2`.
/// Code that stores or compares the number or string sees a different member.
/// Exceptions: values that are not literals on either side, such as `auto()`, and the same number
/// or string written another way, such as `2` and `0x2`.
pub struct EnumMemberValueChanged;

impl Compare for EnumMemberValueChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "ENUM_MEMBER_VALUE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Value,
        codes: &[Code::ValueChanged],
        message: "enum member {symbol} changed value: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["enum_case"])
            .into_iter()
            .filter_map(|pair| {
                let (from, to) = (pair.old.value()?, pair.new.value()?);
                Literal::changed(from, to)
                    .then(|| Hit::about(pair.new, format!("{from} -> {to}")).change(from, to))
            })
            .collect()
    }
}
