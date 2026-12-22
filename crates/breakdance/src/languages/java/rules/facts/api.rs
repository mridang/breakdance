//! What the Java rules ask of a change: its public types and members, the members it removes,
//! and the abstract methods it adds.

use super::compat;
use super::inheritance::Inheritance;
use super::member::Member;
use crate::ir::rules::core::change::SymbolPair;
use crate::ir::rules::core::side::Side;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::rules::core::{Change, Hit};
use crate::ir::vocab::SymbolKind;
use std::collections::HashSet;

/// The Java reading of a change. Symbols are matched by qualified name and visited in load order;
/// each symbol is reported once, with the kind and location it has on the old side.
pub(crate) trait Api {
    /// A hit at each symbol, once per qualified name, where the old side declares it.
    fn report<'a>(&'a self, symbols: Vec<&'a Symbol>) -> Vec<Hit>;

    /// A hit at each public type of `kind` on both sides for which `changed` holds, filled by
    /// `fill` from the pair of old and new symbols.
    fn changed_types(
        &self,
        kind: SymbolKind,
        changed: impl Fn(SymbolPair<'_>) -> bool,
        fill: impl Fn(Hit, SymbolPair<'_>) -> Hit,
    ) -> Vec<Hit>;

    /// A hit at each public or protected member of a public container, of one of `kinds`, that
    /// keeps its kind on the new side and for which `changed` holds, filled by `fill`.
    fn changed_members(
        &self,
        kinds: &[SymbolKind],
        changed: impl Fn(SymbolPair<'_>) -> bool,
        fill: impl Fn(Hit, SymbolPair<'_>) -> Hit,
    ) -> Vec<Hit>;

    /// A hit at each public or protected constant of a public container that the new side still
    /// declares, but no longer as a compile-time constant: it lost `static` or `final`, or its
    /// initializer stopped being a constant. The new symbol may have any kind. `fill` supplies
    /// the rest of the hit from the pair.
    fn lost_constants(&self, fill: impl Fn(Hit, SymbolPair<'_>) -> Hit) -> Vec<Hit>;

    /// A hit at each member that a public container declares itself, that `keep` accepts, and
    /// that the container no longer has on the new side.
    fn removed_declared(&self, keep: impl Fn(&Symbol) -> bool) -> Vec<Hit>;

    /// A hit at each public container that inherited a member `keep` accepts and no longer has
    /// it on the new side.
    fn removed_inherited(&self, keep: impl Fn(&Symbol) -> bool) -> Vec<Hit>;

    /// Whether the member is declared by a public type that the new side still declares and that no
    /// longer has it, so the rules for declared members already report it there.
    fn reported_where_declared(&self, member: &Symbol) -> bool;

    /// Each member of a public container that `keep` accepts, given whether the container
    /// declares it itself, and that the container no longer has, with the container.
    fn removed(&self, keep: impl Fn(&Symbol, bool) -> bool) -> Vec<(&Symbol, &Symbol)>;

    /// A hit at each public container of `kind` on both sides that declares an abstract method
    /// the old side did not have. A class counts only when it is abstract itself.
    fn abstract_methods_added(&self, kind: SymbolKind) -> Vec<Hit>;

    /// Whether a removed method can still be called as before: it is one of the methods every
    /// type has from `Object`, or a method of the new side accepts every old call.
    fn still_callable(&self, member: &Symbol) -> bool;
}

impl Api for Change {
    fn report<'a>(&'a self, symbols: Vec<&'a Symbol>) -> Vec<Hit> {
        Side::distinct(symbols)
            .into_iter()
            .map(|symbol| Hit::at(self.base().get(symbol.qualified()).unwrap_or(symbol)))
            .collect()
    }

    fn changed_types(
        &self,
        kind: SymbolKind,
        changed: impl Fn(SymbolPair<'_>) -> bool,
        fill: impl Fn(Hit, SymbolPair<'_>) -> Hit,
    ) -> Vec<Hit> {
        let pairs = self.public_pairs().into_iter();
        let found = pairs.filter(|pair| pair.old.shares_kind(pair.new, &[kind]) && changed(*pair));
        fill_pairs(found.collect(), fill)
    }

    fn changed_members(
        &self,
        kinds: &[SymbolKind],
        changed: impl Fn(SymbolPair<'_>) -> bool,
        fill: impl Fn(Hit, SymbolPair<'_>) -> Hit,
    ) -> Vec<Hit> {
        let found = self.base().symbols().iter().filter(|old| {
            let container = old
                .parent()
                .is_some_and(|parent| self.base().is_public(parent));
            old.is_any(kinds) && old.is_exposed() && container
        });
        let pairs = found.filter_map(|old| self.head().get(old.qualified()).map(|new| (old, new)));
        let hits = pairs
            .map(|(old, new)| SymbolPair { old, new })
            .filter(|pair| pair.old.shares_kind(pair.new, kinds) && changed(*pair));
        fill_pairs(hits.collect(), fill)
    }

    fn lost_constants(&self, fill: impl Fn(Hit, SymbolPair<'_>) -> Hit) -> Vec<Hit> {
        let found = self.base().symbols().iter().filter(|old| {
            let container = old
                .parent()
                .is_some_and(|parent| self.base().is_public(parent));
            old.is_kind(SymbolKind::Constant) && old.is_exposed() && container
        });
        let lost = found.filter_map(|old| {
            let new = self.head().get(old.qualified())?;
            (!new.is_kind(SymbolKind::Constant)).then_some(SymbolPair { old, new })
        });
        fill_pairs(lost.collect(), fill)
    }

    fn removed_declared(&self, keep: impl Fn(&Symbol) -> bool) -> Vec<Hit> {
        let gone = self.removed(|member, own| own && keep(member));
        self.report(gone.into_iter().map(|(_, member)| member).collect())
    }

    fn removed_inherited(&self, keep: impl Fn(&Symbol) -> bool) -> Vec<Hit> {
        let gone = self.removed(|member, own| !own && keep(member));
        let gone: Vec<_> = gone
            .into_iter()
            .filter(|(_, member)| !self.reported_where_declared(member))
            .collect();
        let mut seen = HashSet::new();
        gone.into_iter()
            .filter(|(container, _)| seen.insert(container.qualified().to_string()))
            .map(|(container, member)| Hit::at(container).member(member))
            .collect()
    }

    fn reported_where_declared(&self, member: &Symbol) -> bool {
        member.parent().is_some_and(|parent| {
            self.base().is_public(parent)
                && self.head().declares(parent)
                && !self.head().signatures(parent).contains(member.signature())
        })
    }

    fn removed(&self, keep: impl Fn(&Symbol, bool) -> bool) -> Vec<(&Symbol, &Symbol)> {
        self.base()
            .public_symbols()
            .filter(|container| self.head().declares(container.qualified()))
            .filter(|container| {
                !self
                    .head()
                    .get(container.qualified())
                    .is_some_and(|new| container.changed_kind(new))
            })
            .flat_map(|container| {
                let name = container.qualified();
                let after = self.head().signatures(name);
                self.base()
                    .members(name)
                    .into_iter()
                    .filter(|member| keep(member, member.parent() == Some(name)))
                    .filter(|member| !after.contains(member.signature()))
                    .filter(|member| !self.still_callable(member))
                    .map(|member| (container, member))
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    fn still_callable(&self, member: &Symbol) -> bool {
        member.is_kind(SymbolKind::Method)
            && (compat::is_object_method(member.signature())
                || compat::call_still_resolves(self, member))
    }

    fn abstract_methods_added(&self, kind: SymbolKind) -> Vec<Hit> {
        let containers = self.head().symbols().iter().filter(|new| {
            let name = new.qualified();
            new.is_kind(kind)
                && self.head().is_public(name)
                && self.base().is_public(name)
                && self.base().get(name).is_some_and(|old| old.is_kind(kind))
                && (kind != SymbolKind::Class || new.has_modifier("abstract"))
        });
        containers
            .filter_map(|new| {
                let before = self.base().signatures(new.qualified());
                let now = self.head().signatures(new.qualified());
                let replaced: HashSet<&str> = self
                    .base()
                    .children(new.qualified())
                    .into_iter()
                    .filter(|member| {
                        member.is_kind(SymbolKind::Method) && !now.contains(member.signature())
                    })
                    .map(Symbol::name)
                    .collect();
                let added = self
                    .head()
                    .children(new.qualified())
                    .into_iter()
                    .find(|member| {
                        member.is_kind(SymbolKind::Method)
                            && member.has_modifier("abstract")
                            && !before.contains(member.signature())
                            && !replaced.contains(member.name())
                    })?;
                let old = self.base().get(new.qualified()).unwrap_or(new);
                Some(Hit::at(old).member(added))
            })
            .collect()
    }
}

/// One hit per pair, at the old symbol, with `fill` adding the facts from the pair. A symbol that
/// appears more than once keeps its first pair.
pub(crate) fn fill_pairs<'a>(
    pairs: Vec<SymbolPair<'a>>,
    fill: impl Fn(Hit, SymbolPair<'a>) -> Hit,
) -> Vec<Hit> {
    let mut seen = HashSet::new();
    pairs
        .into_iter()
        .filter(|pair| seen.insert(pair.old.qualified().to_string()))
        .map(|pair| fill(Hit::at(pair.old), pair))
        .collect()
}

#[cfg(test)]
#[path = "api.test.rs"]
mod tests;
