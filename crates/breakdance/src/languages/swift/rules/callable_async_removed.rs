//! The async rule: a public callable stops being `async`.

use super::prelude::*;

/// CALLABLE_ASYNC_REMOVED catches a public function, method or initializer that loses `async`.
///
/// Old: `public func load() async`. New: `public func load()`. A caller that still writes `await`
/// gets a warning, and nothing else changes for it.
///
/// It is a review finding, not a break: every call still compiles. A type that overrides the
/// callable or implements it as a protocol requirement must drop `async` too, and a reference to
/// it changes its type. Exceptions: a callable that gains `async` is reported by the complete
/// comparison, since callers must now await it.
pub struct CallableAsyncRemoved;

impl Compare for CallableAsyncRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "CALLABLE_ASYNC_REMOVED",
        severity: Severity::Review,
        category: Category::Modifier,
        codes: &[Code::ModifierRemoved],
        message: "public {kind} {symbol} is no longer async",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.callable_hits(|pair| {
            pair.lost_modifier("async")
                .then(|| Hit::at(pair.new).modifier("async"))
        })
    }
}
