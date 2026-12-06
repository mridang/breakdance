//! What the TypeScript rules ask of one snapshot: which symbols sit at a path, which names are
//! containers or interfaces, and which members are public. The rules ask these about every symbol,
//! so the lookups are answered from tables that are built once per snapshot, not by rescanning it.

use super::group::Group;
use super::member::Member;
use crate::ir::rules::core::side::Side;
use crate::ir::rules::core::symbol::Symbol;
use std::collections::{HashMap, HashSet};

/// The symbols of one snapshot keyed by their path, `(container, name)`, the two parts of
/// `Member::path`. Building it is one pass over the snapshot; each lookup is then a hash probe.
pub(crate) struct Paths<'a> {
    by_container: HashMap<&'a str, HashMap<&'a str, Vec<&'a Symbol>>>,
}

impl<'a> Paths<'a> {
    /// Indexes every symbol of the snapshot by its container and its name.
    pub(crate) fn of(side: &'a Side) -> Self {
        let mut by_container: HashMap<&'a str, HashMap<&'a str, Vec<&'a Symbol>>> = HashMap::new();
        for symbol in side.symbols() {
            by_container
                .entry(symbol.container())
                .or_default()
                .entry(symbol.name())
                .or_default()
                .push(symbol);
        }
        Self { by_container }
    }

    /// The symbols at this container and name, one per declaration, in load order.
    pub(crate) fn at(&self, container: &str, name: &str) -> &[&'a Symbol] {
        self.by_container
            .get(container)
            .and_then(|names| names.get(name))
            .map_or(&[], Vec::as_slice)
    }

    /// Whether some symbol sits at this container and name.
    pub(crate) fn has(&self, container: &str, name: &str) -> bool {
        !self.at(container, name).is_empty()
    }
}

/// The TypeScript reading of one snapshot. A name counts as a container or an interface when any
/// symbol declared under it is one, so merged declarations all count.
pub(crate) trait TypeScriptSide {
    /// The qualified names of the symbols whose group passes the test. Built once and probed per
    /// symbol, so a rule asks it once rather than once per member.
    fn groups_named(&self, test: fn(Group) -> bool) -> HashSet<&str>;

    /// The members that are API and whose container is a container both here and in `other` (the
    /// root always is), in load order. A member is API when it is public, or when it is protected
    /// and its class is public API here, since a subclass in another module can reach it.
    fn public_members(&self, other: &Side) -> Vec<&Symbol>;
}

impl TypeScriptSide for Side {
    fn groups_named(&self, test: fn(Group) -> bool) -> HashSet<&str> {
        self.symbols()
            .iter()
            .filter(|s| s.group().is_some_and(test))
            .map(|s| s.qualified())
            .collect()
    }

    fn public_members(&self, other: &Side) -> Vec<&Symbol> {
        let classes: HashSet<&str> = self
            .symbols()
            .iter()
            .filter(|s| s.in_public_api() && s.group() == Some(Group::Class))
            .map(|s| s.qualified())
            .collect();
        let containers = self.groups_named(Group::is_container);
        let other_containers = other.groups_named(Group::is_container);
        self.symbols()
            .iter()
            .filter(|s| {
                s.in_public_api() || (s.is_declared_protected() && classes.contains(s.container()))
            })
            .filter(|s| {
                let container = s.container();
                container.is_empty()
                    || (containers.contains(container) && other_containers.contains(container))
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "side.test.rs"]
mod tests;
