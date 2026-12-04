//! One side of a snapshot pair: every symbol of the snapshot and the relations derived from them.

use super::{Member, Sym};
use std::collections::{HashMap, HashSet};

/// The facts of one snapshot, with the lookups the rules need.
#[derive(Debug, Default)]
pub(crate) struct Side {
    /// Every symbol, in load order.
    pub(crate) syms: Vec<Sym>,
    /// The index of the first symbol with each qualified name.
    pub(crate) index: HashMap<String, usize>,
    /// The indices of each container's own symbols, in load order.
    pub(crate) children: HashMap<String, Vec<usize>>,
    /// The qualified names of public symbols whose every container is public too.
    pub(crate) public: HashSet<String>,
    /// The members of each container, inherited ones included.
    pub(crate) members: HashMap<String, Vec<Member>>,
    /// The declaring ids of each `(container, signature)` pair.
    pub(crate) declared: HashMap<(String, String), Vec<String>>,
}

impl Side {
    /// The symbol with this qualified name, if this side has one (the first, when repeated).
    pub fn get(&self, qualified: &str) -> Option<&Sym> {
        self.index.get(qualified).map(|&i| &self.syms[i])
    }

    /// Whether the symbol with this qualified name is public, with every container public too.
    pub fn is_public(&self, qualified: &str) -> bool {
        self.public.contains(qualified)
    }

    /// Whether the container that declares `sym` is public, so the member is part of the API.
    pub fn is_in_public_container(&self, sym: &Sym) -> bool {
        sym.parent.as_deref().is_some_and(|p| self.is_public(p))
    }

    /// Own members of `container` (symbols whose parent is it), in load order.
    pub fn own_members(&self, container: &str) -> Vec<&Sym> {
        self.children
            .get(container)
            .map(|v| v.iter().map(|&i| &self.syms[i]).collect())
            .unwrap_or_default()
    }

    /// The members of `container` as seen from it: its own, then inherited ones.
    pub fn members(&self, container: &str) -> &[Member] {
        self.members
            .get(container)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    /// Whether `container` has a member with this signature.
    pub fn has_member(&self, container: &str, sig: &str) -> bool {
        self.declared
            .contains_key(&(container.to_string(), sig.to_string()))
    }

    /// The declaring ids of the members of `container` with this signature (the same signature can
    /// come from more than one declaration).
    pub fn declarations(&self, container: &str, sig: &str) -> &[String] {
        self.declared
            .get(&(container.to_string(), sig.to_string()))
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    /// Every symbol of this side, in load order.
    pub fn symbols(&self) -> &[Sym] {
        &self.syms
    }
}
