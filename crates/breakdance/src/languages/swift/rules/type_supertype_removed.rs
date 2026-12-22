//! The conformance rule: a public type stops listing a supertype or conformance it had.

use super::prelude::*;
use crate::ir::rules::core::change::SymbolPair;

/// TYPE_SUPERTYPE_REMOVED catches a public type that no longer lists a supertype or conformance it
/// had.
///
/// Old: `public struct Token: Codable, Hashable`. New: `public struct Token: Codable`. Code that
/// passes a `Token` where a `Hashable` is needed, or that uses it as a dictionary key, stops
/// compiling.
///
/// It breaks users because every use that relied on the lost protocol no longer type-checks.
/// Exceptions: a conformance that is gained is never reported, and a type that is not public on
/// both sides is skipped. DocC lists the conformances a type gets from another one, so a lost
/// conformance that a lost one implies is not reported again: losing `Actor` also loses
/// `AnyActor`, `Sendable` and `SendableMetatype`, and losing `Sendable` loses `SendableMetatype`.
/// An enum that loses `Equatable` or `Hashable` because one of its cases gained an associated
/// value is reported once, as that case being removed. `Copyable` and `Escapable` are inferred for every type, so they are not reported next to another
/// lost conformance.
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
            let lost = pair.lost_supertypes();
            let stated: Vec<&str> = lost
                .iter()
                .copied()
                .filter(|ty| !lost.iter().any(|other| implies(other, ty)))
                .filter(|ty| !is_given_to_plain_enums(change, pair, ty))
                .collect();
            stated
                .into_iter()
                .map(move |ty| Hit::at(pair.new).before(ty).with("conformance", ty))
        })
    }
}

/// Whether the enum lost `Equatable` or `Hashable` because a case gained an associated value: the
/// compiler gives those two to an enum whose cases carry none, so the changed case is the one
/// finding.
pub(super) fn is_given_to_plain_enums(change: &Change, pair: SymbolPair<'_>, ty: &str) -> bool {
    pair.new.is_kind(SymbolKind::Enum)
        && matches!(bare(ty), "Equatable" | "Hashable")
        && change.gained_payload(pair.new)
}

/// The name of a supertype without its module, as in `Sendable` for `Swift.Sendable`.
pub(super) fn bare(ty: &str) -> &str {
    ty.rsplit('.').next().unwrap_or(ty)
}

/// Whether losing `lost` also loses `implied`: the standard library makes `Actor` imply `AnyActor`,
/// `Sendable` and `SendableMetatype`, and the compiler infers `Copyable` and `Escapable`, which are
/// implied by any other lost supertype.
pub(super) fn implies(lost: &str, implied: &str) -> bool {
    let (lost, implied) = (bare(lost), bare(implied));
    let by = match lost {
        "Actor" => &["AnyActor", "Sendable", "SendableMetatype"][..],
        "AnyActor" | "GlobalActor" | "Error" => &["Sendable", "SendableMetatype"],
        "Sendable" => &["SendableMetatype"],
        _ => &[],
    };
    let inferred = |name: &str| matches!(name, "Copyable" | "Escapable");
    by.contains(&implied) || (inferred(implied) && !inferred(lost) && lost != implied)
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "type_supertype_removed.test.rs"]
mod tests;
