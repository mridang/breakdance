//! The passing rules: a parameter changes between a labelled and an unlabelled form, or how it is
//! passed.

use super::prelude::*;
use crate::ir::rules::core::param::Param;

/// PARAMETER_REFERENCE_CHANGED catches a parameter that starts or stops being passed `inout`.
///
/// Old: `func read(into buffer: Data)`. New: `func read(into buffer: inout Data)`. Calls that pass
/// a value rather than a variable stop compiling.
///
/// It breaks users because `inout` changes what a call must pass and whether the callee can write
/// back. Exceptions: only a parameter present on both sides, at the same position and name, is
/// compared.
pub struct ParameterReferenceChanged;

/// The word that names how a parameter is passed for the taxonomy: `inout` when it is passed by
/// reference, `value` otherwise.
fn passing_word(param: &Param) -> &'static str {
    if param.is_by_reference() {
        "inout"
    } else {
        "value"
    }
}

impl Compare for ParameterReferenceChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_REFERENCE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ParameterPassingChanged],
        message: "public {symbol} parameter {name} changed how it is passed",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.param_hits(|param| {
            param.reference_changed().then(|| {
                param
                    .hit()
                    .parameter(param.new.name())
                    .change(passing_word(param.old), passing_word(param.new))
            })
        })
    }
}
