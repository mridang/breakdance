//! What the TypeScript rules ask of one snapshot: which symbols sit at a path, which names are
//! containers or interfaces, and which members are public.

use super::group::Group;
use super::member::Member;
use crate::ir::rules::core::side::Side;
use crate::ir::rules::core::symbol::Symbol;
use std::collections::HashSet;

/// The TypeScript reading of one snapshot. A name counts as a container or an interface when any
/// symbol declared under it is one, so merged declarations all count.
pub(crate) trait TypeScriptSide {
    /// The symbols at this path, one per declaration, in load order.
    fn at_path(&self, path: &str) -> Vec<&Symbol>;

    /// Whether some symbol sits at this path.
    fn has_path(&self, path: &str) -> bool;

    /// Whether a symbol of this qualified name has a group that passes the test.
    fn names(&self, qualified: &str, test: fn(Group) -> bool) -> bool;

    /// Whether a symbol of this qualified name is an interface.
    fn is_interface(&self, qualified: &str) -> bool;

    /// The members that are API and whose container is a container both here and in `other` (the
    /// root always is), in load order. A member is API when it is public, or when it is protected
    /// and its class is public API here, since a subclass in another module can reach it.
    fn public_members(&self, other: &Side) -> Vec<&Symbol>;
}

impl TypeScriptSide for Side {
    fn at_path(&self, path: &str) -> Vec<&Symbol> {
        self.symbols().iter().filter(|s| s.path() == path).collect()
    }

    fn has_path(&self, path: &str) -> bool {
        self.symbols().iter().any(|s| s.path() == path)
    }

    fn names(&self, qualified: &str, test: fn(Group) -> bool) -> bool {
        self.symbols()
            .iter()
            .any(|s| s.qualified() == qualified && s.group().is_some_and(test))
    }

    fn is_interface(&self, qualified: &str) -> bool {
        self.names(qualified, |group| group == Group::Interface)
    }

    fn public_members(&self, other: &Side) -> Vec<&Symbol> {
        let classes: HashSet<&str> = self
            .symbols()
            .iter()
            .filter(|s| s.in_public_api() && s.group() == Some(Group::Class))
            .map(|s| s.qualified())
            .collect();
        self.symbols()
            .iter()
            .filter(|s| {
                s.in_public_api() || (s.is_declared_protected() && classes.contains(s.container()))
            })
            .filter(|s| {
                let container = s.container();
                container.is_empty()
                    || (self.names(container, Group::is_container)
                        && other.names(container, Group::is_container))
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "side.test.rs"]
mod tests;
