//! A change as the Swift rules read it: the public API of both snapshots, paired by qualified
//! name and visited in qualified-name order.

use super::member::Member;
use super::pair::SwiftPair;
use super::param::ParamPair;
use crate::ir::rules::core::change::{Change, SymbolPair};
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::vocab::SymbolKind;

/// The Swift reading of a change. A symbol is public API when it is public and every ancestor is
/// public too, which is what SwiftPM's diagnose counts.
pub(crate) trait SwiftChange {
    /// The hits `found` gives for each symbol that is public API on both sides.
    fn pair_hits<'a, H: IntoIterator<Item = Hit>>(
        &'a self,
        found: impl Fn(SymbolPair<'a>) -> H,
    ) -> Vec<Hit>;

    /// Like `pair_hits`, for the pairs whose new symbol is callable.
    fn callable_hits<'a, H: IntoIterator<Item = Hit>>(
        &'a self,
        found: impl Fn(SymbolPair<'a>) -> H,
    ) -> Vec<Hit>;

    /// A hit at the new symbol of each public pair that `changed` accepts.
    fn changed(&self, changed: impl Fn(SymbolPair<'_>) -> bool) -> Vec<Hit>;

    /// The hit `found` gives for each parameter matched by position and name on a public pair.
    fn param_hits<'a>(&'a self, found: impl Fn(ParamPair<'a>) -> Option<Hit>) -> Vec<Hit>;

    /// A hit at each new public symbol that `keep` accepts, that the old snapshot did not declare
    /// at all, and whose parent is public API of the `container` kind on both sides.
    fn added_to(&self, container: SymbolKind, keep: impl Fn(&Symbol) -> bool) -> Vec<Hit>;

    /// Whether the named symbol is public API of this kind on both sides.
    fn is_kind_on_both(&self, qualified: &str, kind: SymbolKind) -> bool;
}

impl SwiftChange for Change {
    fn pair_hits<'a, H: IntoIterator<Item = Hit>>(
        &'a self,
        found: impl Fn(SymbolPair<'a>) -> H,
    ) -> Vec<Hit> {
        self.public_pairs_by_name()
            .into_iter()
            .flat_map(found)
            .collect()
    }

    fn callable_hits<'a, H: IntoIterator<Item = Hit>>(
        &'a self,
        found: impl Fn(SymbolPair<'a>) -> H,
    ) -> Vec<Hit> {
        self.pair_hits(|pair| {
            pair.new
                .is_callable()
                .then(|| found(pair))
                .into_iter()
                .flatten()
        })
    }

    fn changed(&self, changed: impl Fn(SymbolPair<'_>) -> bool) -> Vec<Hit> {
        self.pair_hits(|pair| changed(pair).then(|| Hit::at(pair.new)))
    }

    fn param_hits<'a>(&'a self, found: impl Fn(ParamPair<'a>) -> Option<Hit>) -> Vec<Hit> {
        self.pair_hits(|pair| {
            pair.matched_params()
                .into_iter()
                .filter_map(&found)
                .collect::<Vec<_>>()
        })
    }

    fn added_to(&self, container: SymbolKind, keep: impl Fn(&Symbol) -> bool) -> Vec<Hit> {
        self.added_by_name()
            .into_iter()
            .filter(|s| self.new().is_public(s.qualified()) && keep(s))
            .filter(|s| {
                s.parent()
                    .is_some_and(|parent| self.is_kind_on_both(parent, container))
            })
            .map(Hit::at)
            .collect()
    }

    fn is_kind_on_both(&self, qualified: &str, kind: SymbolKind) -> bool {
        [self.old(), self.new()].into_iter().all(|side| {
            side.is_public(qualified) && side.get(qualified).is_some_and(|s| s.is_kind(kind))
        })
    }
}
