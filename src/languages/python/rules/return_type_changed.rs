//! RETURN_TYPE_CHANGED (Griffe's ReturnChangedTypeBreakage): Griffe only reports a return
//! annotation that disappeared. Any other change of the return type counts as compatible.

use super::prelude::*;

/// Catches a return annotation that disappears, which is the only return-type change Griffe reports
/// as breaking.
/// Old: `def f() -> int`; new: `def f()`.
/// Code that uses the result as a typed value loses the type information it relied on.
/// Exceptions: any other change of the return type counts as compatible.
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
            let vanished = pair.old.returns().filter(|_| pair.new.returns().is_none());
            vanished.map(|old| format!("{old} -> (none)"))
        })
    }
}
