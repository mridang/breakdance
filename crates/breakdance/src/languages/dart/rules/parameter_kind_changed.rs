//! The Dart rule that a parameter of a shared callable changed between positional and named.

use super::prelude::*;

/// A parameter that keeps its position and name but switches between positional and named. Calls
/// written for the old form no longer bind it.
///
/// Example: `void move(int x)` becomes `void move({int x})`. Callers that pass `x` positionally
/// stop compiling.
pub struct ParameterKindChanged;

impl Compare for ParameterKindChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_KIND_CHANGED",
        severity: Severity::Breaking,
        category: Category::Signature,
        codes: &[Code::ParameterPassingChanged],
        message: "public {symbol} changed the kind of parameter {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let word = |kind: &str| {
            if kind == "keyword_only" {
                "named"
            } else {
                "positional"
            }
        };
        DartChange::of(change).param_facts(|pair, o, n| {
            let same = o.position() == n.position() && o.name() == n.name();
            (same && o.kind() != n.kind()).then(|| {
                Hit::about(
                    pair.new,
                    format!("{}: {} -> {}", n.name(), word(o.kind()), word(n.kind())),
                )
                .parameter(n.name())
                .change(word(o.kind()), word(n.kind()))
            })
        })
    }
}
