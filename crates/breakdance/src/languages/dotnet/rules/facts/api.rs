//! What the .NET rules ask of a change: its API pairs, removals, new obligations, and changed
//! parameters.

use super::member::Member;
use crate::ir::rules::core::change::{Change, SymbolPair};
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::param::Param;
use crate::ir::rules::core::symbol::Symbol;

/// The .NET reading of a change. Symbols are matched by qualified name and visited in
/// qualified-name order.
pub(crate) trait Api {
    /// The API symbols of the old side that the new side still has.
    fn api_pairs(&self) -> Vec<SymbolPair<'_>>;

    /// The old symbols that `keep` accepts and that the new side no longer has. A member the
    /// new side still has as a widened overload is not removed. Each hit is at the old symbol.
    fn removed(&self, keep: impl Fn(&Symbol) -> bool) -> Vec<Hit>;

    /// The new callable members that others must implement or inherit: members added to an
    /// existing interface, or abstract members added to an existing base type.
    fn added_obligations(&self) -> Vec<Hit>;

    /// A hit naming `{param}` for each parameter of an API pair, in the new order, that the old
    /// side has under the same name and that `changed` accepts as `(old, new)`. `fill` adds the
    /// change's old and new text to the hit.
    fn changed_params(
        &self,
        changed: impl Fn(&Param, &Param) -> bool,
        fill: impl Fn(Hit, &Param, &Param) -> Hit,
    ) -> Vec<Hit>;
}

impl Api for Change {
    fn api_pairs(&self) -> Vec<SymbolPair<'_>> {
        self.pairs_by_name(Symbol::is_api)
    }

    fn removed(&self, keep: impl Fn(&Symbol) -> bool) -> Vec<Hit> {
        self.removed_by_name()
            .into_iter()
            .filter(|old| keep(old) && !old.is_widened_in(self.head()))
            .map(Hit::at)
            .collect()
    }

    fn added_obligations(&self) -> Vec<Hit> {
        self.added_by_name()
            .into_iter()
            .filter(|new| {
                let parent = new.parent().and_then(|name| self.base().get(name));
                new.is_obligation() && parent.is_some_and(|parent| new.is_obliged_by(parent))
            })
            .map(Hit::at)
            .collect()
    }

    fn changed_params(
        &self,
        changed: impl Fn(&Param, &Param) -> bool,
        fill: impl Fn(Hit, &Param, &Param) -> Hit,
    ) -> Vec<Hit> {
        self.api_pairs()
            .into_iter()
            .flat_map(|pair| {
                pair.params_from_new()
                    .into_iter()
                    .filter_map(|(old, new)| {
                        old.filter(|old| changed(old, new)).map(|old| (old, new))
                    })
                    .map(|(old, new)| {
                        let hit = Hit::at(pair.new)
                            .with("param", new.name())
                            .parameter(new.name());
                        fill(hit, old, new)
                    })
                    .collect::<Vec<_>>()
            })
            .collect()
    }
}
