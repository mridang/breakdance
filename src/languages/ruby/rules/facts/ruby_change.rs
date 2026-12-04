//! A change as the Ruby rules read it: every symbol both snapshots declare, public or not, in
//! qualified-name order, reported about the old symbol and located at the new one; and the members
//! that went away or moved between the instance and the singleton scope.

use super::member::{CALLABLE, MEMBERS, Member};
use crate::ir::rules::core::change::{Change, SymbolPair};
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::symbol::Symbol;

/// Longest superclass chain followed when looking for an inherited method.
const MAX_ANCESTORS: usize = 64;

/// A change as the Ruby rules read it.
#[derive(Clone, Copy)]
pub(crate) struct RubyChange<'a> {
    change: &'a Change,
}

impl<'a> RubyChange<'a> {
    /// The Ruby reading of the change.
    pub(crate) fn of(change: &'a Change) -> Self {
        Self { change }
    }

    /// The hits `grade` finds on each symbol both snapshots declare, in qualified-name order.
    pub(crate) fn hits<H: IntoIterator<Item = Hit>>(
        self,
        grade: impl Fn(SymbolPair<'a>) -> H,
    ) -> Vec<Hit> {
        let pairs = self.change.pairs_by_name(|_| true).into_iter();
        pairs.flat_map(grade).collect()
    }

    /// Like `hits`, for the pairs whose old symbol is a method or a constructor.
    pub(crate) fn callable_hits<H: IntoIterator<Item = Hit>>(
        self,
        grade: impl Fn(SymbolPair<'a>) -> H,
    ) -> Vec<Hit> {
        self.hits(|pair| {
            pair.old
                .is_any(&CALLABLE)
                .then(|| grade(pair))
                .into_iter()
                .flatten()
        })
    }

    /// A hit about the old symbol of the pair, located where the new one is declared.
    pub(crate) fn hit(pair: SymbolPair<'_>) -> Hit {
        Hit::at(pair.old).located_at(pair.new)
    }

    /// Like `hit`, with the `{from}` and `{to}` values of the message.
    pub(crate) fn transition(pair: SymbolPair<'_>, from: &str, to: &str) -> Hit {
        Self::hit(pair).with("from", from).with("to", to)
    }

    /// A hit at each public symbol of the old snapshot, in load order, that the new snapshot no
    /// longer declares and that is not still reachable there.
    pub(crate) fn removed(self) -> Vec<Hit> {
        let (old, new) = (self.change.old(), self.change.new());
        let gone = old
            .symbols()
            .iter()
            .filter(|s| s.is_public() && !new.declares(s.qualified()));
        gone.filter(|s| !old.get(s.qualified()).is_some_and(|m| self.is_moved(m)))
            .map(Hit::at)
            .collect()
    }

    /// A hit at each public member of the old snapshot, written with the `from` separator, that
    /// moved to the other scope, located at its twin there.
    pub(crate) fn scope_changes(self, from: &str) -> Vec<Hit> {
        let members = self.change.old().symbols_by_name().into_iter();
        members
            .filter(|o| o.is_public() && o.separator() == Some(from))
            .filter_map(|o| Some(Hit::at(o).located_at(self.scope_twin(o)?)))
            .collect()
    }

    /// Whether the member is still reachable in the new snapshot, through an ancestor of its class
    /// or as the twin in the other scope, so removing it from its class is not a removal.
    fn is_moved(self, member: &Symbol) -> bool {
        let inherited = member.is_any(&MEMBERS)
            && member
                .parent()
                .is_some_and(|parent| self.provided_by(member, parent, 0));
        inherited || self.scope_twin(member).is_some()
    }

    /// Whether an ancestor of `class` in the new snapshot, found through the recorded superclasses,
    /// still defines a member of this name that is not private.
    fn provided_by(self, member: &Symbol, class: &str, depth: usize) -> bool {
        let new = self.change.new();
        let ancestor = (depth < MAX_ANCESTORS)
            .then(|| new.get(class)?.superclass())
            .flatten();
        let Some((sep, sup)) = member.separator().zip(ancestor) else {
            return false;
        };
        let candidate = format!("{sup}{sep}{}", member.name());
        new.get(&candidate).is_some_and(|found| !found.is_private())
            || self.provided_by(member, &sup, depth + 1)
    }

    /// The member of the other scope with the same name: `A#m` for `A.m` and `A.m` for `A#m`. Ruby
    /// names a singleton method and an instance method of one name with different separators, so a
    /// method that moved between the two has no symbol under its old name in the new snapshot.
    fn scope_twin(self, member: &Symbol) -> Option<&'a Symbol> {
        let new = self.change.new();
        if !member.is_any(&MEMBERS) || new.declares(member.qualified()) {
            return None;
        }
        let parent = member.parent()?;
        let other = match member.separator()? {
            "#" => ".",
            "." => "#",
            _ => return None,
        };
        new.get(&format!("{parent}{other}{}", member.name()))
    }
}
