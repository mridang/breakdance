//! An item page: a struct, enum, union, trait, alias, function, constant, static or macro.

use super::callable::Callable;
use super::declaration::Declaration;
use super::declared::Declared;
use super::deprecation::Badge;
use super::draft::Draft;
use super::generic::Generic;
use super::head::Head;
use super::item_constant::ConstItem;
use super::item_kind::ItemKind;
use super::names::Names;
use super::node::Node;
use super::reading::{Found, Reading};
use super::rust_sig::RustSig;
use super::scope::Scope;
use super::stripped::Stripped;
use super::type_item::TypeItem;
use super::where_clause::WhereClause;
use crate::base::html::{Entry, collapse_whitespace};
use crate::model::{Symbol, Visibility};

/// A page for one item, read with the names its links resolve to.
pub(crate) struct ItemPage<'a> {
    head: Head<'a>,
    kind: ItemKind,
    names: Names,
}

impl<'a> ItemPage<'a> {
    const DEPRECATED: &'static str = ".stab.deprecated";
    const PORTABILITY: &'static str = ".stab.portability";

    pub(crate) fn new(head: Head<'a>, kind: ItemKind) -> Self {
        let names = Names::of(head.node(), head.krate());
        Self { head, kind, names }
    }

    pub(crate) fn node(&self) -> Node<'a> {
        self.head.node()
    }

    /// The scope a declaration on this page resolves its names in.
    pub(crate) fn scope(&self) -> Scope<'_> {
        Scope::new(self.head.krate(), &self.names)
    }

    /// The entry of the page: the item and what sits beneath it.
    pub(crate) fn entry(&self) -> Entry<RustSig> {
        self.read().into_entry("item", self.head.version(), false)
    }

    /// Reads the item's symbol from its declaration, then its members.
    pub(crate) fn read(&self) -> Reading {
        let module = self.head.module();
        let name = self.head.name();
        let mut sym = Symbol::new(format!("{module}::{name}"), self.kind.kind(), name);
        sym.parent = Some(module.to_string());
        sym.visibility = Visibility::Public;
        sym.internal = name.starts_with("__");
        sym.docs = self.head.docs();
        sym.deprecated = self
            .head
            .item_text(Self::DEPRECATED)
            .map(|t| Badge(t).deprecation());
        let mut draft = Draft::new(sym);
        draft.extras.portability = self.head.item_text(Self::PORTABILITY);
        let decl = Declaration::of(self.node());
        let raw = decl.raw();
        let text = collapse_whitespace(&raw);
        draft.extras.stripped = Stripped::of_declaration(&raw);
        for attr in decl.attributes() {
            if attr.is_non_exhaustive() {
                draft.symbol.modifiers.push("non_exhaustive".into());
            }
            draft.symbol.annotations.push(attr.text());
        }
        let mut found = Found::default();
        self.fill(&decl.wheres(), &text, &mut draft, &mut found);
        Reading { own: draft, found }
    }

    /// Fills the symbol and its members for the item's kind.
    fn fill(&self, wheres: &str, text: &str, draft: &mut Draft, found: &mut Found) {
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

#[cfg(test)]
#[path = "item_page.test.rs"]
mod tests;
