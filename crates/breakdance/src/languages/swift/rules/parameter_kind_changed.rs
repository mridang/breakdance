//! The passing rules: a parameter changes between a labelled and an unlabelled form, or how it is
//! passed.

use super::prelude::*;

/// PARAMETER_KIND_CHANGED catches a parameter whose kind changes between labelled, unlabelled and
/// variadic forms.
///
/// Old: `func log(_ message: String)`. New: `func log(message: String)`. Calls that omit the label
/// stop compiling.
///
/// It breaks users because the call shape the parameter accepts changes. Exceptions: a change that
/// involves passing by reference is left to PARAMETER_REFERENCE_CHANGED, so it is not reported
/// here.
pub struct ParameterKindChanged;

impl Compare for ParameterKindChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_KIND_CHANGED",
        severity: Severity::Breaking,
        category: Category::Signature,
        codes: &[Code::ParameterPassingChanged],
        message: "public {symbol} parameter {name} changed kind from {from} to {to}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.param_hits(|param| {
            param.kind_changed().then(|| {
                param
                    .hit()
                    .parameter(param.new.name())
                    .change(param.old.kind(), param.new.kind())
                    .with("from", param.old.kind())
                    .with("to", param.new.kind())
            })
        })
    }
}
