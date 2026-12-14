//! The conformance rule: a public type stops listing a supertype or conformance it had.

use super::prelude::*;

/// TYPE_SUPERTYPE_REMOVED catches a public type that no longer lists a supertype or conformance it
/// had.
///
/// Old: `public struct Token: Codable, Hashable`. New: `public struct Token: Codable`. Code that
/// passes a `Token` where a `Hashable` is needed, or that uses it as a dictionary key, stops
/// compiling.
///
/// It breaks users because every use that relied on the lost protocol no longer type-checks.
/// Exceptions: a conformance that is gained is never reported, and a type that is not public on
/// both sides is skipped.
pub struct TypeSupertypeRemoved;

impl Compare for TypeSupertypeRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "TYPE_SUPERTYPE_REMOVED",
        severity: Severity::Breaking,
        category: Category::Supertype,
        codes: &[Code::ParentRemoved],
        message: "public {symbol} removed conformance to {conformance}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.pair_hits(|pair| {
            pair.lost_supertypes()
                .into_iter()
                .map(move |ty| Hit::at(pair.new).before(ty).with("conformance", ty))
        })
    }
}
