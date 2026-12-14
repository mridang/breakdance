//! The type parameter rule: a public symbol gains a bound on one of its type parameters.

use super::prelude::*;

/// GENERIC_CONSTRAINT_ADDED catches a new bound on a type parameter that both sides declare.
///
/// Old: `public func store<T>(_ value: T)`. New: `public func store<T: Codable>(_ value: T)`. A
/// caller that passes a type outside the new bound no longer compiles.
///
/// It breaks users because every call whose type argument does not meet the new bound is rejected.
/// Exceptions: a type parameter that the old symbol did not have is a new parameter, not a new
/// bound, so it is not reported; a bound that already existed is not reported again.
pub struct GenericConstraintAdded;

impl Compare for GenericConstraintAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "GENERIC_CONSTRAINT_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::TypeGenericsChanged],
        message: "public {kind} {symbol} type parameter {name} gained constraint {bound}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.pair_hits(|pair| {
            pair.gained_bounds_by_name()
                .into_iter()
                .map(move |(name, bound)| {
                    Hit::at(pair.new)
                        .change("(none)", format!("{name}: {bound}"))
                        .with("name", name)
                        .with("bound", bound)
                })
        })
    }
}
