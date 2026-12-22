//! PARAMETER_TYPE_CHANGED: a parameter's declared type text changed at the same position.

use super::prelude::*;

/// PARAMETER_TYPE_CHANGED: a parameter's declared type text changed at the same position.
///
/// Example: old `greet(name: string)`, new `greet(name: number)`.
/// Why: arguments that were valid for the old type stop compiling.
/// Exceptions: a widening, where the old type is assignable to the new one (for example
/// `"a" | "b"` to `string`, or an object type that gains optional members), breaks no caller
/// and is not reported. A generic reference that
/// gains the default argument its alias declares names the same type, so it is not reported.
pub struct ParameterTypeChanged;

impl Compare for ParameterTypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_TYPE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::ParameterTypeChanged],
        message: "{symbol} parameter type changed: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.callable_hits(|pair| {
            let params = pair.same_position_params().into_iter();
            let aliases = pair.aliases();
            params
                .filter(move |(old, new)| {
                    old.type_differs_from(new) && !old.widens_to(new, &aliases)
                })
                .map(move |(old, new)| {
                    pair.new
                        .hit(old.change_detail(new))
                        .code(Code::ParameterTypeChanged)
                        .parameter(old.name())
                        .change(
                            old.type_text().unwrap_or("(none)"),
                            new.type_text().unwrap_or("(none)"),
                        )
                })
        })
    }
}
