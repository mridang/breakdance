//! A change as the TypeScript rules read it: the old public members paired by path with the new
//! members, each hit reported once.

use super::group::Group;
use super::member::{Member, Passing};
use super::pair::TypeScriptPair;
use super::side::{Paths, TypeScriptSide};
use crate::ir::rules::core::change::{Change, SymbolPair};
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::symbol::Symbol;

/// The TypeScript reading of a change. The old public members (see
/// `TypeScriptSide::public_members`) are each paired with every new member at the same path, in
/// old load order. Every hit list drops a hit whose symbol and detail repeat an earlier one, so
/// overloads at one path report a change once.
pub(crate) trait TypeScriptChange {
    /// Every old public member paired with each new member at the same path, in old load order.
    fn paired(&self) -> Vec<SymbolPair<'_>>;

    /// The old public members with no member at their path in the new snapshot, in load order.
    fn removed_members(&self) -> Vec<&Symbol>;

    /// The old overloads of a callable that the new snapshot still declares, but under which no
    /// overload takes every call the old one took, in load order. A path with one old member is
    /// never searched: a changed signature there is a change, not a removal.
    fn removed_overloads(&self) -> Vec<&Symbol>;

    /// The hits `found` gives for each pair.
    fn paired_hits<'a, H: IntoIterator<Item = Hit>>(
        &'a self,
        found: impl Fn(SymbolPair<'a>) -> H,
    ) -> Vec<Hit>;

    /// Like `paired_hits`, for the pairs where both sides have a group, so their kinds compare.
    fn grouped_hits<'a, H: IntoIterator<Item = Hit>>(
        &'a self,
        found: impl Fn(SymbolPair<'a>) -> H,
    ) -> Vec<Hit>;

    /// Like `paired_hits`, for the pairs of callables: both sides in the callable group.
    fn callable_hits<'a, H: IntoIterator<Item = Hit>>(
        &'a self,
        found: impl Fn(SymbolPair<'a>) -> H,
    ) -> Vec<Hit>;
}

/// The new members an old member is compared with: the one with the same qualified name when there
/// is one, so an overload meets its own signature. Without one, the only new member at the path
/// when the path has a single old member too, and none otherwise.
fn counterparts<'a>(old: &Symbol, old_paths: &Paths<'a>, new_paths: &Paths<'a>) -> Vec<&'a Symbol> {
    let (container, name) = (old.container(), old.name());
    let at_path = new_paths.at(container, name);
    let same: Vec<&Symbol> = at_path
        .iter()
        .copied()
        .filter(|new| new.qualified() == old.qualified())
        .collect();
    let single = old_paths.at(container, name).len() == 1 && at_path.len() == 1;
    match (same.is_empty(), single) {
        (false, _) => same,
        (true, true) => at_path.to_vec(),
        (true, false) => Vec::new(),
    }
}

/// Whether the new overload takes every call the old one took: each old parameter has one at its
/// position that keeps its type or widens it (a side without a type takes any), and the new one
/// requires nothing the old one did not pass.
fn takes_all_of(old: &Symbol, new: &Symbol) -> bool {
    let pair = SymbolPair { old, new };
    let aliases = pair.aliases();
    let takes = old.params().iter().all(|p| {
        new.parameter_at(p.position()).is_some_and(|n| {
            p.type_text().is_none() || n.type_text().is_none() || p.widens_to(n, &aliases)
        })
    });
    takes
        && new
            .params()
            .iter()
            .filter(|p| p.is_required())
            .all(|p| old.parameter_at(p.position()).is_some())
}

impl TypeScriptChange for Change {
    fn paired(&self) -> Vec<SymbolPair<'_>> {
        let (old_paths, new_paths) = (Paths::of(self.base()), Paths::of(self.head()));
        let old = self.base().public_members(self.head()).into_iter();
        old.flat_map(|old| {
            let new = counterparts(old, &old_paths, &new_paths).into_iter();
            new.map(move |new| SymbolPair { old, new })
        })
        .collect()
    }

    fn removed_members(&self) -> Vec<&Symbol> {
        let new_paths = Paths::of(self.head());
        let old = self.base().public_members(self.head()).into_iter();
        old.filter(|old| !new_paths.has(old.container(), old.name()))
            .filter(|old| !self.lost_with_parent(old))
            .collect()
    }

    fn removed_overloads(&self) -> Vec<&Symbol> {
        let (old_paths, new_paths) = (Paths::of(self.base()), Paths::of(self.head()));
        let old = self.base().public_members(self.head()).into_iter();
        let overloaded = old.filter(|old| {
            old.group() == Some(Group::Callable)
                && old_paths.at(old.container(), old.name()).len() > 1
        });
        overloaded
            .filter(|old| {
                let new = new_paths.at(old.container(), old.name());
                !new.is_empty()
                    && !new
                        .iter()
                        .any(|new| new.qualified() == old.qualified() || takes_all_of(old, new))
            })
            .collect()
    }

    fn paired_hits<'a, H: IntoIterator<Item = Hit>>(
        &'a self,
        found: impl Fn(SymbolPair<'a>) -> H,
    ) -> Vec<Hit> {
        Hit::first_per_detail(self.paired().into_iter().flat_map(found).collect())
    }

    fn grouped_hits<'a, H: IntoIterator<Item = Hit>>(
        &'a self,
        found: impl Fn(SymbolPair<'a>) -> H,
    ) -> Vec<Hit> {
        self.paired_hits(|pair| {
            let grouped = pair.old.group().is_some() && pair.new.group().is_some();
            grouped.then(|| found(pair)).into_iter().flatten()
        })
    }

    fn callable_hits<'a, H: IntoIterator<Item = Hit>>(
        &'a self,
        found: impl Fn(SymbolPair<'a>) -> H,
    ) -> Vec<Hit> {
        self.paired_hits(|pair| {
            let callable = pair.both_are(Group::Callable);
            callable.then(|| found(pair)).into_iter().flatten()
        })
    }
}

#[cfg(test)]
#[path = "change.test.rs"]
mod tests;
