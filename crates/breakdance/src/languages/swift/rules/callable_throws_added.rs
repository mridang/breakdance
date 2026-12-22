//! The throws rule: a public callable starts to throw, or throws something its callers did not
//! handle before.

use super::prelude::*;

/// The type a bare `throws` throws.
const ANY_ERROR: &str = "any Error";

/// CALLABLE_THROWS_ADDED catches a public function, method or initializer that gains `throws`, or
/// whose typed throws changes to another type.
///
/// Old: `public func load()`. New: `public func load() throws`. A call that is not marked `try`
/// stops compiling. Old: `func load() throws(ParseError)`. New: `func load() throws(IOError)`. A
/// `catch` that handles only `ParseError` no longer covers the call.
///
/// It breaks users because every caller must now handle the error. Exceptions: a callable that
/// already threw `any Error` and now throws one typed error narrows what it throws, so it is not
/// reported; a callable that stops throwing is not reported; a callable that only rethrows
/// throws nothing of its own, so it counts as not throwing.
pub struct CallableThrowsAdded;

impl Compare for CallableThrowsAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "CALLABLE_THROWS_ADDED",
        severity: Severity::Breaking,
        category: Category::Signature,
        codes: &[Code::ErrorAdded],
        message: "public {kind} {symbol} can now throw {error}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.callable_hits(|pair| {
            let thrown = match (pair.old.thrown(), pair.new.thrown()) {
                (None, Some(now)) => Some(now),
                (Some(was), Some(now)) if was != now && was != ANY_ERROR => Some(now),
                _ => None,
            };
            thrown.map(|now| Hit::at(pair.new).after(now.clone()).with("error", now))
        })
    }
}
