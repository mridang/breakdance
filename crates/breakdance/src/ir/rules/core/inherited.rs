//! A member that a class only had through a base it no longer has.

use super::change::Change;
use super::symbol::Symbol;

/// The attribute that names the member a symbol was copied from on a subclass page.
const INHERITED_FROM: &str = "ext.inherited_from";

impl Change {
    /// Whether the old snapshot lists the symbol as inherited, the new class no longer descends
    /// from the type that declared it, and a type that is public in both snapshots dropped the
    /// link. The removed parent reported on that type then accounts for the missing member. A page
    /// can name the nearest base as the origin although that base only inherited the member too,
    /// so the member of that base is followed up the chain.
    pub(crate) fn lost_with_parent(&self, symbol: &Symbol) -> bool {
        self.lost_within(symbol, self.base().symbols().len())
    }

    /// Whether the symbol went with a parent, following at most `steps` origins.
    fn lost_within(&self, symbol: &Symbol, steps: usize) -> bool {
        let origin = symbol
            .shape()
            .attribute(INHERITED_FROM)
            .and_then(|value| serde_json::from_str::<String>(value).ok());
        let declaring = origin
            .as_deref()
            .and_then(|path| path.rsplit_once(['.', '#']))
            .map(|(declaring, _)| declaring);
        let (Some(declaring), Some(owner)) = (declaring, symbol.parent()) else {
            return false;
        };
        let dropped = !self.head().ancestors(owner).contains(declaring)
            && std::iter::once(owner.to_string())
                .chain(self.base().ancestors(owner))
                .any(|link| self.dropped_the_way_to(&link, declaring));
        dropped
            || (steps > 0
                && self
                    .base()
                    .children(declaring)
                    .into_iter()
                    .filter(|origin| origin.name() == symbol.name())
                    .any(|origin| self.lost_within(origin, steps - 1)))
    }

    /// Whether the type `link`, public on both sides, lost a parent that is `declaring` or
    /// descends from it.
    fn dropped_the_way_to(&self, link: &str, declaring: &str) -> bool {
        let public = self.base().is_public(link) && self.head().is_public(link);
        let (Some(old), Some(new)) = (self.base().get(link), self.head().get(link)) else {
            return false;
        };
        public
            && old
                .shape()
                .supertype_names()
                .difference(new.shape().supertype_names())
                .any(|parent| {
                    parent == declaring || self.base().ancestors(parent).contains(declaring)
                })
    }
}

#[cfg(test)]
#[path = "inherited.test.rs"]
mod tests;
