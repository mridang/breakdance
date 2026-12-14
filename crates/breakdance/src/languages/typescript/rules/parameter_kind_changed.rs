//! PARAMETER_KIND_CHANGED: a parameter at the same position changed between rest and fixed.

use super::prelude::*;

/// PARAMETER_KIND_CHANGED: a parameter at the same position changed between rest and fixed.
///
/// Example: old `join(sep: string, part: string)`, new `join(sep: string, ...parts: string[])`.
/// Why: call sites that pass a fixed number of arguments no longer match the signature.
/// Exceptions: positions where both sides have the same kind.
pub struct ParameterKindChanged;

impl Compare for ParameterKindChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_KIND_CHANGED",
        severity: Severity::Breaking,
        category: Category::Signature,
        codes: &[Code::ParameterPassingChanged],
        message: "{symbol} parameter {detail} changed kind",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.callable_hits(|pair| {
            let params = pair.same_position_params().into_iter();
            params
                .filter(|(old, new)| old.is_rest() != new.is_rest())
                .map(move |(old, new)| {
                    pair.new
                        .hit(new.name())
                        .parameter(new.name())
                        .change(old.kind(), new.kind())
                })
        })
    }
}
