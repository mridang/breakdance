//! The PHP rule RETURN_TYPE_CHANGED: A callable's declared return type changes or is dropped.

use super::prelude::*;

/// A callable's declared return type changes or is dropped. Gaining `|null` narrows nothing and is
/// not reported.
///
/// Example: `function run(): int` becomes `function run(): string`, or loses its return type.
///
/// Breaks callers that use the returned value as the old type.
///
/// Exceptions: adding `|null` to the return type is not reported.
pub struct ReturnTypeChanged;

impl Compare for ReturnTypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "RETURN_TYPE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::ReturnTypeChanged],
        message: "return type of {symbol} changed: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PhpChange::of(change).hits(|pair| {
            let old = pair
                .old
                .returns()
                .filter(|_| PhpChange::is_callable(pair.old))?;
            match pair.new.returns() {
                None => Some(format!("{old} -> no type")),
                Some(new) if !old.eq_ignore_ascii_case(new) && !PhpChange::is_null_of(old, new) => {
                    Some(format!("{old} -> {new}"))
                }
                Some(_) => None,
            }
        })
    }
}
