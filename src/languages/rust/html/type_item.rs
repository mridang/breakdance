//! The type-like items: structs, unions, enums, traits, trait aliases and type aliases. Each reads
//! its generics and its members from the declaration and the page.

use super::declared::Declared;
use super::draft::Draft;
use super::fields::FieldList;
use super::generic::Generic;
use super::impls::ImplList;
use super::item_kind::ItemKind;
use super::item_page::ItemPage;
use super::reading::Found;
use super::variants::VariantList;
use super::where_clause::WhereClause;

/// One type-like item: its kind, its name, and its collapsed declaration and where-clause text.
pub(crate) struct TypeItem<'d> {
    pub(crate) kind: ItemKind,
    pub(crate) name: &'d str,
    pub(crate) decl: &'d str,
    pub(crate) wheres: &'d str,
}

impl TypeItem<'_> {
    /// Fills the symbol and its members from the declaration after the keyword and name.
    pub(crate) fn fill(&self, page: &ItemPage<'_>, draft: &mut Draft, found: &mut Found) {
        let kw = self.kind.keyword();
        let id = draft.symbol.id.clone();
        let head = format!("{kw} {}", self.name);
        let rest = self
            .decl
            .split_once(&head)
            .map(|x| x.1)
            .unwrap_or("")
            .trim_start();
        let (gens, after) = Generic::leading(rest);
        let after = after.trim_start();
        let sc = page.scope().with(&Generic::names(&gens)).with_self(&id);
        let declared = Declared {
            gens,
            wheres: WhereClause(self.wheres.to_string()),
        };
        declared.apply(&mut draft.symbol, &mut draft.extras, &sc);
        match kw {
            "struct" => {
                let shape = if after.starts_with('{') {
                    "plain"
                } else if after.starts_with('(') {
                    "tuple"
                } else {
                    "unit"
                };
                draft.extras.struct_kind = Some(shape);
                found
                    .members
                    .extend(FieldList(page.node()).fields(&sc, &id));
            }
            "union" => found
                .members
                .extend(FieldList(page.node()).fields(&sc, &id)),
            "enum" => found
                .members
                .extend(VariantList(page.node()).variants(&sc, &id)),
            "trait" => self.fill_trait(page, draft, found, &sc, after, &declared.wheres),
            _ => {
                if let Some(t) = after.strip_prefix('=') {
                    draft.symbol.ty = Some(sc.type_ref(t.trim().trim_end_matches(';')));
                }
            }
        }
        if kw != "type" {
            ImplList(page.node()).apply(&sc, &id, draft, found);
        }
    }
}
