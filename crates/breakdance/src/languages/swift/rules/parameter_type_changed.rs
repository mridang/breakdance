//! The parameter type and default rules: a parameter's type changes, or its default is dropped.

use super::prelude::*;

/// PARAMETER_TYPE_CHANGED catches a parameter at the same position and with the same name whose
/// type changes.
///
/// Old: `func send(_ data: Data)`. New: `func send(_ data: String)`. Calls passing `Data` no longer
/// compile.
///
/// It breaks users because a caller's argument must match the declared type. Exceptions: a
/// parameter that moves to another position or changes its name is not matched, so it is not
/// reported here.
pub struct ParameterTypeChanged;

impl Compare for ParameterTypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_TYPE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::ParameterTypeChanged],
        message: "public {symbol} parameter {name} changed type from {from} to {to}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.param_hits(|param| {
            let renames = types::Renames::of(change, param.symbol);
            let differs = param.old.type_differs_from(param.new)
                && types::shift_of(&renames, param).is_none();
            differs.then(|| {
                param
                    .hit()
                    .parameter(param.new.name())
                    .code(Code::ParameterTypeChanged)
                    .change(param.old.written_type(), param.new.written_type())
                    .with("from", param.old.written_type())
                    .with("to", param.new.written_type())
            })
        })
    }
}
