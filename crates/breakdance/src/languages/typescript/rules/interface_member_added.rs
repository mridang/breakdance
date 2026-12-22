//! INTERFACE_MEMBER_ADDED: a required member is added to an interface that exists on both sides.

use super::prelude::*;

/// INTERFACE_MEMBER_ADDED: a required member is added to an interface that exists on both sides.
///
/// Example: old `interface Store { get(key: string): string }`, new adds `  delete(key: string):
/// void`.
/// Why: every type that implements the interface must add the member, or stops compiling.
/// Exceptions: optional members, and members of a container that is not an interface on both
/// sides.
pub struct InterfaceMemberAdded;

impl Compare for InterfaceMemberAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "INTERFACE_MEMBER_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::MemberRequirementAdded],
        message: "{symbol} was added as a required interface member",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let (old, new) = (change.base(), change.head());
        let old_paths = Paths::of(old);
        let old_interfaces = old.groups_named(|g| g == Group::Interface);
        let new_interfaces = new.groups_named(|g| g == Group::Interface);
        let added = new
            .symbols()
            .iter()
            .filter(|m| {
                m.is_declared_public()
                    && !m.is_optional()
                    && !old_paths.has(m.container(), m.name())
            })
            .filter(|m| {
                old_interfaces.contains(m.container()) && new_interfaces.contains(m.container())
            });
        Hit::first_per_detail(added.map(|m| m.hit("")).collect())
    }
}
