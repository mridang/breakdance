//! The PHP rule PARAMETER_KIND_CHANGED: A parameter switches between variadic and positional.

use super::prelude::*;

/// A parameter of the same name switches between variadic and positional.
///
/// Example: `run(...$items)` becomes `run($items)`.
///
/// Breaks callers that pass several arguments, or that pass an array to the parameter.
///
/// Exceptions: parameters are matched by name, so a renamed parameter is not compared.
pub struct ParameterKindChanged;

impl Compare for ParameterKindChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_KIND_CHANGED",
        severity: Severity::Breaking,
        category: Category::Signature,
        codes: &[Code::ParameterPassingChanged],
        message: "parameter of {symbol} changed kind: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let word = |variadic: bool| if variadic { "variadic" } else { "positional" };
        PhpChange::of(change).callable_hits(|pair| {
            pair.old.params().iter().filter_map(move |o| {
                let n = pair.new.params().iter().find(|n| n.name() == o.name())?;
                (o.is_variadic() != n.is_variadic()).then(|| {
                    Graded::new(format!(
                        "{}: {} -> {}",
                        o.name(),
                        word(o.is_variadic()),
                        word(n.is_variadic())
                    ))
                    .parameter(o.name())
                    .change(word(o.is_variadic()), word(n.is_variadic()))
                })
            })
        })
    }
}
