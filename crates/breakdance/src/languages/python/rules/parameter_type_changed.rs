//! PARAMETER_TYPE_CHANGED: a parameter annotation changes to a different type text on both sides.

use super::prelude::*;

/// Catches a parameter annotation that changes to a different type text on both sides.
/// Old: `def f(a: int)`; new: `def f(a: str)`.
/// Type checkers reject callers that pass the old type.
/// Old: `def f(a: Union[str, bytes])`; new: `def f(a: str)`: callers that pass bytes stop checking.
/// Exceptions: widening to `| None`, `Optional[...]` or a union that keeps the old members, such as
/// `def f(a: str)` to `def f(a: Union[str, bytes])`, which keeps every argument the old annotation
/// accepted, a name that is an alias of the old type (`IntAlias` after `IntAlias = int`), a standard collection widened to a supertype with the same type arguments, such as
/// `List[int]` to `Sequence[int]`, and an annotation present on one side only.
pub struct ParameterTypeChanged;

impl Compare for ParameterTypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_TYPE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::ParameterTypeChanged],
        message: "parameter of {symbol} changed type: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PyChange::of(change).param_hits(Code::ParameterTypeChanged, ParamChange::type_changed)
    }
}
