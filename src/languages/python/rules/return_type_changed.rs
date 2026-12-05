//! RETURN_TYPE_CHANGED: Griffe reports only a return annotation that disappears. A changed one is
//! reported here as well, with the widening exception the parameter type rule uses.

use super::prelude::*;

/// Catches a return annotation that disappears, or that changes to a different type text.
/// Old: `def f() -> int`; new: `def f()`, or `def f() -> str`.
/// Code that uses the result as the old type no longer type-checks.
/// Exceptions: widening the old annotation to `| None` or `Optional[...]`, the same exception the
/// parameter type rule makes. An annotation present on one side only is reported only when it
/// disappears.
pub struct ReturnTypeChanged;

impl Compare for ReturnTypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "RETURN_TYPE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        message: "return type of {symbol} changed: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PyChange::of(change).hits(MemberPair::is_function, |pair| {
            match (pair.old.returns(), pair.new.returns()) {
                (Some(old), None) => Some(format!("{old} -> (none)")),
                (Some(old), Some(new)) => Annotation::between(old, new)
                    .filter(|change| !change.widens())
                    .map(|_| format!("{old} -> {new}")),
                (None, _) => None,
            }
        })
    }
}
