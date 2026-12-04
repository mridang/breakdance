//! The trait case of a type item: its supertraits, its auto and unsafe markers, its provided
//! methods, and whether it is dyn compatible.

use super::assoc::AssocItem;
use super::draft::Draft;
use super::item_page::ItemPage;
use super::node::Skip;
use super::reading::Found;
use super::scope::Scope;
use super::supertraits::Supertraits;
use super::type_item::TypeItem;
use super::where_clause::WhereClause;

impl TypeItem<'_> {
    const DYN_INFO: &'static str = ".dyn-compatibility-info";
    const METHODS: &'static str = "div.methods > section";

    pub(super) fn fill_trait(
        &self,
        page: &ItemPage<'_>,
        draft: &mut Draft,
        found: &mut Found,
        sc: &Scope<'_>,
        after: &str,
        wheres: &WhereClause,
    ) {
        let id = draft.symbol.id.clone();
        Supertraits { after, wheres }.read(sc, &mut draft.symbol.supertypes);
        if self.decl.contains("unsafe trait") {
            draft.symbol.modifiers.push("unsafe".into());
        }
        if self.decl.contains("auto trait") {
            draft.symbol.modifiers.push("auto".into());
        }
        for m in page.node().select(Self::METHODS) {
            let provided = m.attr("id").starts_with("method.");
            AssocItem(m).read(sc, &id, None, provided, found);
        }
        if let Some(d) = page.node().first(Self::DYN_INFO) {
            let t = d.text(Skip::Nothing);
            if t.contains("not dyn compatible") || t.contains("not object safe") {
                draft.extras.dyn_compatible = Some(false);
            } else if t.contains("dyn compatible") || t.contains("object safe") {
                draft.extras.dyn_compatible = Some(true);
            }
        }
    }
}
