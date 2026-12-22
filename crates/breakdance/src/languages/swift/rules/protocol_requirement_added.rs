//! The protocol rule: a public protocol that exists on both sides gains a requirement.

use super::prelude::*;

/// PROTOCOL_REQUIREMENT_ADDED catches a new method, property or associated type requirement on a
/// public protocol.
///
/// Old: `public protocol Store { func load() }`. New: `public protocol Store { func load(); func
/// save() }`. Every type that conforms to `Store` must now implement `save()`. A new `associatedtype
/// Item` is a requirement too: every conforming type must now name its `Item`.
///
/// It breaks users because each conforming type that lacks the requirement no longer compiles.
/// Exceptions: a requirement that a protocol extension supplies a default for is not reported,
/// since DocC documents the default under the same name and conforming types still compile; an
/// associated type with a default (`associatedtype Item = Int`) is not reported either; a
/// requirement that already existed is not reported.
pub struct ProtocolRequirementAdded;

impl Compare for ProtocolRequirementAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "PROTOCOL_REQUIREMENT_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::MemberRequirementAdded],
        message: "public {kind} {symbol} was added as a requirement of a public protocol",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.added_to(SymbolKind::Protocol, |requirement| {
            (requirement.is_method_or_property() || requirement.is_associated_type())
                && !requirement.has_default()
                && !requirement.is_extension_only()
        })
    }
}
