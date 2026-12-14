//! The PHP rule PARAMETER_TYPE_CHANGED: A parameter's type stops accepting every value it accepted.

use super::prelude::*;

/// A parameter's type changes so that the new type no longer accepts every value the old one did.
///
/// Example: `run(int $a)` becomes `run(string $a)`.
///
/// Breaks callers that pass values of the old type, which now fail at runtime.
///
/// The type of an abstract method or an interface's method is reported on any change, since its
/// implementers must match it. Otherwise a wider type is not reported, since every caller still
/// passes a value the new type accepts: adding `null` (`?int`, `int|null`), adding another member
/// (`int|string`), or `mixed`, and a constructor's type is only checked for callers.
/// Type names compare case-insensitively, and a missing new type is not reported.
pub struct ParameterTypeChanged;

impl Compare for ParameterTypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_TYPE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::ParameterTypeChanged, Code::ParameterPassingChanged],
        message: "parameter of {symbol} changed type: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let php = PhpChange::of(change);
        php.callable_hits(|pair| {
            let binds = php.binds_implementers(pair.old);
            pair.old
                .params()
                .iter()
                .zip(pair.new.params())
                .map(|(o, n)| (o, o.written_type(), n.written_type()))
                .filter(move |(_, old, new)| PhpChange::type_reported(binds, new, old))
                .map(|(o, old, new)| {
                    Graded::new(format!("{}: {} -> {new}", o.name(), PhpChange::label(old)))
                        .code(Code::ParameterTypeChanged)
                        .parameter(o.name())
                        .change(PhpChange::absent(old), new)
                })
        })
    }
}
