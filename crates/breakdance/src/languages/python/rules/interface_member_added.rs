//! INTERFACE_MEMBER_ADDED: a public member is added to a Protocol, a required key is added to a
//! TypedDict, or an abstract member is added
//! to an abstract base class (`ABC`). Every class that implements the old container must now
//! define the new member. A member is new when its qualified name is absent from the old snapshot
//! and its container is present in both.

use super::prelude::*;

/// Catches a public member added to a Protocol, or an abstract member added to an abstract base
/// class.
/// Old: `class P(Protocol)` with `a`; new: the same class with `a` and `b`.
/// Every class that implements the old protocol or abstract base class must now define `b`, or it
/// can no longer be instantiated or checked.
/// Exceptions: members that already existed, and containers that are neither Protocols nor abstract
/// base classes.
pub struct InterfaceMemberAdded;

impl Compare for InterfaceMemberAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "INTERFACE_MEMBER_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::MemberRequirementAdded],
        message: "{symbol} was added to {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let (old, new) = (change.base(), change.head());
        let added = new
            .symbols()
            .iter()
            .filter(|s| s.visibility() == Some(Visibility::Public) && !old.declares(s.qualified()));
        added
            .filter_map(|member| {
                let owner = new.parent_of(member)?;
                let before = old.get(owner.qualified())?;
                if PyChange::reexported(old, before) && PyChange::reexported(new, owner) {
                    return None;
                }
                let container = Container::of(before)?;
                let detail = container.detail(owner.qualified());
                container
                    .requires(member)
                    .then(|| Hit::about(member, detail))
            })
            .collect()
    }
}
