//! Interface rule: a new required member is added to an interface that exists on both sides.

use super::hit::{Hit, hit};
use super::macros::ts_rule;
use super::pairs::is_interface;
use super::side::Side;
use crate::ir::vocab::Visibility;

/// The new required public members of interfaces that exist on both sides.
fn interface_member_added(old: &Side, new: &Side) -> Vec<Hit> {
    new.members
        .iter()
        .filter(|m| {
            let parent = m.row.parent_name.as_deref().unwrap_or("");
            m.row.visibility == Some(Visibility::Public)
                && !m.optional
                && !old.by_path.contains_key(&m.path)
                && is_interface(old, parent)
                && is_interface(new, parent)
        })
        .map(|m| hit(m, ""))
        .collect()
}

ts_rule!(
    /// INTERFACE_MEMBER_ADDED: a required member is added to an interface that exists on both
    /// sides.
    ///
    /// Example: old `interface Store { get(key: string): string }`, new adds `  delete(key:
    /// string): void`.
    /// Why: every type that implements the interface must add the member, or stops compiling.
    /// Exceptions: optional members, and members of a container that is not an interface on both
    /// sides.
    InterfaceMemberAdded,
    "INTERFACE_MEMBER_ADDED",
    "{symbol} was added as a required interface member",
    interface_member_added
);
