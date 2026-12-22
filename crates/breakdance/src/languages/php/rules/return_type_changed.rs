//! The PHP rule RETURN_TYPE_CHANGED: A callable's declared return type changes or is dropped.

use super::prelude::*;

/// A callable's declared return type changes or is dropped. Gaining `|null` narrows nothing and is
/// not reported.
///
/// Example: `function run(): int` becomes `function run(): string`, or loses its return type.
///
/// Breaks callers that use the returned value as the old type.
///
/// Exceptions: removing `|null` from the return type is not reported, and neither is any
/// narrowing of the return type of a function (`int|string` to `int`), because a function cannot be
/// overridden and every caller that handled the old type still works. A narrowed method is still
/// reported, since a class that overrides it with the old type no longer compiles.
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
                None => Some(Graded::new(format!("{old} -> no type")).change(old, "(none)")),
                Some(new)
                    if !old.eq_ignore_ascii_case(new)
                        && !PhpChange::is_null_of(old, new)
                        && !(pair.old.is_kind(SymbolKind::Function)
                            && PhpChange::accepts(old, new)) =>
                {
                    Some(Graded::new(format!("{old} -> {new}")).change(old, new))
                }
                Some(_) => None,
            }
        })
    }
}
