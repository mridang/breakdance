//! The impl blocks listed on a type's page: inherent members, trait implementations, auto traits
//! and blanket impls.

use super::draft::Draft;
use super::impl_block::ImplBlock;
use super::impl_header::ImplHeader;
use super::node::Node;
use super::reading::Found;
use super::scope::Scope;
use super::text::Text;
use super::trait_impl::TraitImpl;

/// The impl lists of an item page, read from the page's root.
pub(crate) struct ImplList<'a>(pub(crate) Node<'a>);

impl ImplList<'_> {
    const INHERENT: &'static str = "#implementations-list section.impl";
    const TRAIT: &'static str = "#trait-implementations-list section.impl";
    const AUTO: &'static str = "#synthetic-implementations-list section.impl";
    const BLANKET: &'static str = "#blanket-implementations-list section.impl";

    /// Adds the members of inherent impls to `found`, and the trait impls to the draft.
    pub(crate) fn apply(&self, sc: &Scope<'_>, path: &str, draft: &mut Draft, found: &mut Found) {
        for sec in self.0.select(Self::INHERENT) {
            ImplBlock(sec).inherent(sc, path, found);
        }
        let mut trait_impls: Vec<TraitImpl> = vec![];
        for sec in self.0.select(Self::TRAIT) {
            ImplBlock(sec).trait_impl(sc, &mut draft.symbol.supertypes, &mut trait_impls);
        }
        draft.extras.trait_impls = trait_impls;
        draft.extras.auto_traits = self.auto_traits();
        draft.extras.blanket_impls = self
            .0
            .select(Self::BLANKET)
            .into_iter()
            .filter_map(|s| ImplBlock(s).header())
            .collect();
    }

    /// The traits of the auto-trait impls, as written.
    fn auto_traits(&self) -> Vec<String> {
        let mut autos = vec![];
        for sec in self.0.select(Self::AUTO) {
            let Some(header) = ImplBlock(sec).header() else {
                continue;
            };
            let rest = ImplHeader::parse(&header).rest;
            if let Some(i) = Text(&rest).find_top(" for ") {
                autos.push(rest[..i].trim().to_string());
            }
        }
        autos
    }
}
