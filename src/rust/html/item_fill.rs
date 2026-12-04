//! Fills an item's symbol and members from its declaration, one way for each kind of item.

use super::callable::Callable;
use super::declared::Declared;
use super::draft::Draft;
use super::generic::Generic;
use super::item_constant::ConstItem;
use super::item_kind::ItemKind;
use super::item_page::ItemPage;
use super::reading::Found;
use super::type_item::TypeItem;
use super::where_clause::WhereClause;

impl ItemPage<'_> {
    /// Fills the symbol and its members for the item's kind.
    pub(super) fn fill(&self, wheres: &str, text: &str, draft: &mut Draft, found: &mut Found) {
        let name = self.head.name();
        let base = self.scope();
        match self.kind {
            ItemKind::Struct
            | ItemKind::Enum
            | ItemKind::Union
            | ItemKind::Trait
            | ItemKind::TraitAlias
            | ItemKind::Type => TypeItem {
                kind: self.kind,
                name,
                decl: text,
                wheres,
            }
            .fill(self, draft, found),
            ItemKind::Function => match Callable::parse(text) {
                Some(c) => {
                    let sc = base.with(&Generic::names(&c.generics));
                    c.apply(&mut draft.symbol, &mut draft.extras, &sc);
                    let declared = Declared {
                        gens: c.generics,
                        wheres: WhereClause(wheres.to_string()),
                    };
                    declared.apply(&mut draft.symbol, &mut draft.extras, &sc);
                }
                None => found.gap(&draft.symbol.id, "function signature not parsed"),
            },
            ItemKind::Constant | ItemKind::Static => ConstItem {
                kind: self.kind,
                name,
                decl: text,
            }
            .fill(&base, &mut draft.symbol),
            ItemKind::Macro => {}
        }
    }
}
