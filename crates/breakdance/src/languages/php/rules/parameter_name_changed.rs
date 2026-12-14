//! The PHP rule PARAMETER_NAME_CHANGED: A parameter at the same position is renamed.

use super::prelude::*;

/// A parameter keeps its position and gets another name, so callers that pass it by name fail.
///
/// Example: `run($a)` becomes `run($b)`, and `run(a: 1)` stops working.
///
/// Breaks callers that pass the argument by name.
///
/// Exceptions: a callable marked `@no-named-arguments` in the old snapshot takes no named
/// arguments, so its names are not compared. A variadic parameter's name is not compared either.
pub struct ParameterNameChanged;

impl Compare for ParameterNameChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_NAME_CHANGED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ParameterRenamed],
        message: "parameter of {symbol} changed name: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PhpChange::of(change).callable_hits(|pair| {
            let named = !PhpChange::takes_no_names(pair.old);
            let (old, new) = (pair.old.params(), pair.new.params());
            (0..old.len().min(new.len()))
                .filter(move |&at| named && !old[at].is_variadic())
                .filter(|&at| old[at].name() != new[at].name())
                .map(|at| {
                    Graded::new(format!("{} -> {}", old[at].name(), new[at].name()))
                        .change(old[at].name(), new[at].name())
                })
        })
    }
}
