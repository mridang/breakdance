//! The PHP rule NO_NAMED_ARGUMENTS_CHANGED: A callable gains or loses its `@no-named-arguments`
//! tag.

use super::prelude::*;

/// A callable starts or stops being marked `@no-named-arguments`, which says its callers must not
/// pass arguments by name.
///
/// Example: `/** @no-named-arguments */ function run($a)` becomes `function run($a)`.
///
/// Breaks callers that were told by the tag to pass arguments by position, or that now may pass
/// them by name.
pub struct NoNamedArgumentsChanged;

impl Compare for NoNamedArgumentsChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "NO_NAMED_ARGUMENTS_CHANGED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ParameterPassingChanged],
        message: "{symbol} {detail} the @no-named-arguments tag",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PhpChange::of(change).callable_hits(|pair| {
            match (
                PhpChange::takes_no_names(pair.old),
                PhpChange::takes_no_names(pair.new),
            ) {
                (true, false) => Some(
                    Graded::new("removed from")
                        .parameter("(all)")
                        .change("positional", "named"),
                ),
                (false, true) => Some(
                    Graded::new("added to")
                        .parameter("(all)")
                        .change("named", "positional"),
                ),
                _ => None,
            }
        })
    }
}
