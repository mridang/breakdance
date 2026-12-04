//! A change as the TypeScript rules read it: the old public members paired by path with the new
//! members, each hit reported once.

use super::group::Group;
use super::member::Member;
use super::pair::TypeScriptPair;
use super::side::TypeScriptSide;
use crate::ir::rules::core::change::{Change, SymbolPair};
use crate::ir::rules::core::hit::Hit;

/// The TypeScript reading of a change. The old public members (see
/// `TypeScriptSide::public_members`) are each paired with every new member at the same path, in
/// old load order. Every hit list drops a hit whose symbol and detail repeat an earlier one, so
/// overloads at one path report a change once.
pub(crate) trait TypeScriptChange {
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

impl TypeScriptChange for Change {
    fn paired_hits<'a, H: IntoIterator<Item = Hit>>(
        &'a self,
        found: impl Fn(SymbolPair<'a>) -> H,
    ) -> Vec<Hit> {
        let old = self.old().public_members(self.new()).into_iter();
        let pairs = old.flat_map(|old| {
            let new = self.new().at_path(&old.path()).into_iter();
            new.map(move |new| SymbolPair { old, new })
        });
        Hit::first_per_detail(pairs.flat_map(found).collect())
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
