//! The parent rule: a public protocol that now inherits from a protocol it did not.

use super::prelude::*;
use super::type_supertype_removed::{bare, implies};

/// PROTOCOL_SUPERTYPE_ADDED catches a public protocol that gains a parent protocol.
///
/// Old: `public protocol Plugin`. New: `public protocol Plugin: Sendable`. Every type that conforms
/// to `Plugin` must now conform to `Sendable` too, so a conforming type that does not stops
/// compiling.
///
/// It breaks implementers because the new parent adds requirements to every conformance.
/// Exceptions: a type that is not a protocol gains a conformance without harm, so it is not
/// reported. `AnyObject` is the class-bound rule's change. The conformances the compiler infers
/// (`Copyable`, `Escapable` and `SendableMetatype`) are not reported, and neither is a parent that
/// another parent of the new protocol already implies, as `Equatable` is by `Hashable`.
pub struct ProtocolSupertypeAdded;

impl Compare for ProtocolSupertypeAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "PROTOCOL_SUPERTYPE_ADDED",
        severity: Severity::Breaking,
        category: Category::Supertype,
        codes: &[Code::ParentAdded],
        message: "public protocol {symbol} now inherits from {parent}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.pair_hits(|pair| {
            let protocols =
                pair.old.is_kind(SymbolKind::Protocol) && pair.new.is_kind(SymbolKind::Protocol);
            let held: Vec<&str> = pair
                .new
                .shape()
                .supertypes()
                .iter()
                .map(|(_, ty)| ty.as_str())
                .collect();
            let had: Vec<&str> = pair
                .old
                .shape()
                .supertypes()
                .iter()
                .map(|(_, ty)| ty.as_str())
                .collect();
            let stated: Vec<&str> = held
                .iter()
                .copied()
                .filter(|_| protocols)
                .filter(|ty| !had.contains(ty))
                .filter(|ty| {
                    !matches!(
                        bare(ty),
                        "AnyObject" | "Copyable" | "Escapable" | "SendableMetatype"
                    )
                })
                .filter(|ty| {
                    !held.iter().any(|other| {
                        other != ty && (implies(other, ty) || types::refines(other, ty))
                    })
                })
                .collect();
            stated
                .into_iter()
                .map(move |ty| Hit::at(pair.new).after(ty).with("parent", ty))
        })
    }
}
