//! The Dart rule that a shared callable gains `@useResult`.

use super::prelude::*;

/// USE_RESULT_ADDED catches a shared callable that gains `@useResult`, so the analyzer warns when a
/// caller ignores its result.
///
/// Example: `int compute()` becomes `@useResult int compute()`. A call that discards the value now
/// produces a warning.
///
/// It is a review finding, not a break: the code still compiles, but a build that treats warnings
/// as errors fails at each discarded call.
pub struct UseResultAdded;

impl Compare for UseResultAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "USE_RESULT_ADDED",
        severity: Severity::Review,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "public {symbol} gained @useResult",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        DartChange::of(change).facts_of(|pair| {
            let flagged =
                |symbol: &Symbol| symbol.shape().attribute("ext.use_result") == Some("true");
            (!flagged(pair.old) && flagged(pair.new))
                .then(|| Hit::about(pair.new, "use_result".to_string()).modifier("must-use"))
        })
    }
}
