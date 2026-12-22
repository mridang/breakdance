//! The default rule: a parameter keeps its default, but the default expression changes.

use super::prelude::*;

/// PARAMETER_DEFAULT_CHANGED catches a parameter whose default expression changes between the
/// snapshots.
///
/// Old: `func retry(times: Int = 3)`. New: `func retry(times: Int = 5)`. Callers that omitted the
/// argument get a different value without any change to their code.
///
/// It breaks users because the behaviour of an omitted argument silently changes. Exceptions: a
/// parameter that gains or loses its default is not reported here.
pub struct ParameterDefaultChanged;

impl Compare for ParameterDefaultChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_DEFAULT_CHANGED",
        severity: Severity::Breaking,
        category: Category::Value,
        codes: &[Code::DefaultChanged],
        message: "public {symbol} parameter {name} default changed from {from} to {to}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.param_hits(|param| {
            let (from, to) = (param.old.default_text()?, param.new.default_text()?);
            (!types::same_default(from, to)).then(|| {
                param
                    .hit()
                    .parameter(param.new.name())
                    .change(from, to)
                    .with("from", from)
                    .with("to", to)
            })
        })
    }
}
