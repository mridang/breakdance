//! PARAMETER_DECLARATION_REMOVED: a parameter of a function is gone from the new function, and no
//! variadic parameter of the new function absorbs it.

use super::prelude::*;

/// Catches a parameter the old function accepted that the new function no longer has, and that
/// no `*args` or `**kwargs` in the new signature absorbs.
/// Old: `def f(a, b)`; new: `def f(a)`.
/// Callers that pass `b`, by keyword or by position, fail with a `TypeError`.
/// Exceptions: a removed parameter that a variadic parameter of the new signature swallows, and a
/// positional-only parameter that a positional-only parameter at the same position replaces, since
/// no caller can name it.
pub struct ParameterDeclarationRemoved;

impl Compare for ParameterDeclarationRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_DECLARATION_REMOVED",
        severity: Severity::Breaking,
        category: Category::Removed,
        codes: &[Code::ParameterRemoved],
        message: "parameter {detail} was removed from {symbol}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PyChange::of(change).param_hits(Code::ParameterRemoved, ParamChange::removed)
    }
}
