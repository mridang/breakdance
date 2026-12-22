//! The PHP rule METHOD_PARAMETER_ADDED: An overridable method gains an optional parameter.

use super::facts::param::Required;
use super::prelude::*;

/// A method that a subclass can override gains an optional parameter.
///
/// Example: `run($a)` becomes `run($a, $b = 1)`.
///
/// Breaks every subclass that overrides the method with the old parameters, since PHP requires an
/// override to accept every parameter of the method it overrides.
///
/// Exceptions: a required parameter is reported by PARAMETER_REQUIRED_ADDED instead. Private
/// methods and methods of final classes cannot be overridden, so they are not reported. PHP does
/// not check a constructor's signature against the one it overrides, so a constructor is reported
/// only when it is abstract or an interface's.
pub struct MethodParameterAdded;

impl Compare for MethodParameterAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "METHOD_PARAMETER_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::ParameterAdded],
        message: "optional parameter added to {symbol}: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let php = PhpChange::of(change);
        php.callable_hits(|pair| {
            let checked =
                !pair.old.is_kind(SymbolKind::Constructor) || php.binds_implementers(pair.old);
            let overridable = pair.old.parent().is_some() && php.overridable(pair.old) && checked;
            let (old, new) = (pair.old.params(), pair.new.params());
            (old.len()..new.len())
                .filter(|_| overridable)
                .filter(|&at| !new.must_pass(at))
                .map(|at| Graded::new(new[at].name()).parameter(new[at].name()))
                .collect::<Vec<Graded>>()
        })
        .into_iter()
        .map(|hit| hit.impact(Impact::Implementers))
        .collect()
    }
}
