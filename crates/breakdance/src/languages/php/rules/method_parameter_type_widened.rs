//! The PHP rule METHOD_PARAMETER_TYPE_WIDENED: An overridable method accepts a wider parameter type.

use super::prelude::*;

/// An overridable method's parameter type widens so that it accepts more than before.
///
/// Example: `run(int $a)` becomes `run(int|string $a)`.
///
/// Callers are not affected. A subclass that overrides the method with the old type is, since PHP
/// requires an override to accept every value the method it overrides accepts. This is for
/// review, because only the subclasses that override the method fail.
///
/// Exceptions: a constructor is not checked against the one it overrides, a private method and a
/// method of a final class cannot be overridden, a final method cannot be overridden either, and
/// an abstract method's or an interface's type is reported on any change by
/// PARAMETER_TYPE_CHANGED.
pub struct MethodParameterTypeWidened;

impl Compare for MethodParameterTypeWidened {
    const SPEC: RuleSpec = RuleSpec {
        id: "METHOD_PARAMETER_TYPE_WIDENED",
        severity: Severity::Review,
        category: Category::Type,
        codes: &[Code::ParameterTypeChanged],
        message: "parameter of {symbol} accepts a wider type: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let php = PhpChange::of(change);
        php.callable_hits(|pair| {
            let overridable = pair.old.is_kind(SymbolKind::Method)
                && pair.old.parent().is_some()
                && php.overridable(pair.old)
                && !pair.old.has_modifier(Modifier::Final.as_str())
                && !php.binds_implementers(pair.old);
            pair.old
                .params()
                .iter()
                .zip(pair.new.params())
                .map(|(o, n)| (o, o.written_type(), n.written_type()))
                .filter(move |(_, old, new)| overridable && PhpChange::widened(new, old))
                .map(|(o, old, new)| {
                    Graded::new(format!(
                        "{}: {} -> {}",
                        o.name(),
                        old,
                        PhpChange::label(new)
                    ))
                    .code(Code::ParameterTypeChanged)
                    .parameter(o.name())
                    .change(old, PhpChange::absent(new))
                })
        })
    }
}
