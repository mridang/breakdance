//! The associated type rule: a public protocol's associated type gains a bound.

use super::prelude::*;

/// ASSOCIATED_TYPE_CONSTRAINT_ADDED catches an associated type that gains a conformance or a
/// superclass bound.
///
/// Old: `associatedtype Item`. New: `associatedtype Item: Hashable`. A type that conforms to the
/// protocol with an `Item` that is not `Hashable` stops compiling.
///
/// It breaks users because every conforming type must now satisfy the bound. Exceptions: a bound
/// that the associated type already had is not reported, and a bound that is dropped is not
/// reported.
pub struct AssociatedTypeConstraintAdded;

impl Compare for AssociatedTypeConstraintAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "ASSOCIATED_TYPE_CONSTRAINT_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::TypeGenericsChanged],
        message: "public associated type {symbol} gained constraint {bound}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.pair_hits(|pair| {
            let both = pair.old.is_associated_type() && pair.new.is_associated_type();
            let had = pair.old.associated_bounds();
            let bounds = pair.new.associated_bounds();
            let gained: Vec<String> = bounds
                .into_iter()
                .filter(|bound| both && !had.contains(bound))
                .collect();
            let name = pair.new.name().to_string();
            gained.into_iter().map(move |bound| {
                Hit::at(pair.new)
                    .change("(none)", format!("{name}: {bound}"))
                    .with("bound", bound)
            })
        })
    }
}
