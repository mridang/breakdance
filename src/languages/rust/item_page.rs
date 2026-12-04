//! An item page: a struct, enum, union, trait, alias, function, constant, static or macro. The
//! declaration gives the symbol, its generics and its type; the member sections give the fields,
//! variants, associated items and impl blocks the page lists.

use super::members::{AssocItem, FieldList, ImplList, VariantList};
use super::model::{Draft, Extras, Found, ItemKind, Reading, RustSig, Stripped};
use super::page::{Head, Names};
use super::read::{Skip, where_of};
use super::signature::{
    Attribute, Callable, Declared, Generic, Scope, Supertraits, Text, WhereClause, deprecation,
};
use crate::base::html::{Entry, Node, collapse_whitespace};
use crate::model::{Symbol, Visibility};

/// A page for one item, read with the names its links resolve to.
pub(crate) struct ItemPage<'a> {
    /// The page's head: its kind, module, name and version.
    head: Head<'a>,
    /// The item kind the body class names.
    kind: ItemKind,
    /// The links the page holds, which its type names resolve against.
    names: Names,
}

impl<'a> ItemPage<'a> {
    /// The deprecation badge of the item.
    const DEPRECATED: &'static str = ".stab.deprecated";
    /// The portability note of the item (its cfg features).
    const PORTABILITY: &'static str = ".stab.portability";

    /// The page of an item of the given kind.
    pub(crate) fn new(head: Head<'a>, kind: ItemKind) -> Self {
        let names = Names::of(head.node(), head.krate());
        Self { head, kind, names }
    }

    /// The page's root element.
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
    fn read(&self) -> Reading {
        let module = self.head.module();
        let name = self.head.name();
        let sym = Symbol {
            parent: Some(module.to_string()),
            visibility: Visibility::Public,
            internal: name.starts_with("__"),
            docs: self.head.docs(),
            deprecated: self
                .head
                .item_text(Self::DEPRECATED)
                .map(|t| deprecation(&t)),
            ..Symbol::new(format!("{module}::{name}"), self.kind.kind(), name)
        };
        let decl = Declaration::of(self.node());
        let raw = decl.raw();
        let text = collapse_whitespace(&raw);
        let attrs = decl.attributes();
        let symbol = Symbol {
            modifiers: attrs
                .iter()
                .filter(|a| a.is_non_exhaustive())
                .map(|_| "non_exhaustive".to_string())
                .collect(),
            annotations: attrs.iter().map(Attribute::text).collect(),
            ..sym
        };
        let own = Draft {
            symbol,
            extras: Extras {
                portability: self.head.item_text(Self::PORTABILITY),
                stripped: Stripped::of_declaration(&raw),
                ..Extras::default()
            },
        };
        self.fill(&decl.wheres(), &text, own)
    }

    /// Fills the symbol and its members for the item's kind.
    fn fill(&self, wheres: &str, text: &str, own: Draft) -> Reading {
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
            .fill(self, own),
            ItemKind::Function => match Callable::parse(text) {
                Some(c) => {
                    let sc = base.with(&Generic::names(&c.generics));
                    let own = c.apply(own, &sc);
                    let own = Declared {
                        gens: c.generics,
                        wheres: WhereClause(wheres.to_string()),
                    }
                    .apply(own, &sc);
                    Reading {
                        own,
                        found: Found::default(),
                    }
                }
                None => Reading {
                    found: Found::gap(&own.symbol.id, "function signature not parsed"),
                    own,
                },
            },
            ItemKind::Constant | ItemKind::Static => {
                let symbol = ConstItem {
                    kind: self.kind,
                    name,
                    decl: text,
                }
                .fill(&base, own.symbol);
                Reading {
                    own: Draft { symbol, ..own },
                    found: Found::default(),
                }
            }
            ItemKind::Macro => Reading {
                own,
                found: Found::default(),
            },
        }
    }
}

/// The `pre.item-decl code` of a page: the declaration rustdoc prints for the item, when it has
/// one, with its attribute lines above it.
#[derive(Clone, Copy)]
pub(crate) struct Declaration<'a>(Option<Node<'a>>);

impl<'a> Declaration<'a> {
    /// The declaration's code element.
    const CODE: &'static str = "pre.item-decl code";
    /// An attribute line above the declaration.
    const ATTRIBUTE: &'static str = "div.code-attribute";

    /// The declaration of the page whose root is given.
    pub(crate) fn of(page: Node<'a>) -> Self {
        Self(page.first(Self::CODE))
    }

    /// The declaration's text without its where-clause, not normalised.
    pub(crate) fn raw(&self) -> String {
        self.0
            .map(|n| n.raw_text_without(Skip::Where.selectors()))
            .unwrap_or_default()
    }

    /// The declaration's where-clause, normalised; empty when it has none.
    pub(crate) fn wheres(&self) -> String {
        self.0.map(where_of).unwrap_or_default()
    }

    /// The attribute lines above the declaration, in order.
    pub(crate) fn attributes(&self) -> Vec<Attribute> {
        let Some(code) = self.0 else {
            return vec![];
        };
        code.all(Self::ATTRIBUTE)
            .into_iter()
            .map(|a| a.text_without(Skip::Nothing.selectors()))
            .map(|line| Attribute::parse(line.trim_start_matches("#[").trim_end_matches(']')))
            .collect()
    }
}

/// One type-like item: its kind, its name, and its collapsed declaration and where-clause text.
struct TypeItem<'d> {
    /// The item's kind.
    kind: ItemKind,
    /// The item's name.
    name: &'d str,
    /// The collapsed declaration text.
    decl: &'d str,
    /// The where-clause text.
    wheres: &'d str,
}

impl TypeItem<'_> {
    /// The dyn compatibility note of a trait.
    const DYN_INFO: &'static str = ".dyn-compatibility-info";
    /// The provided-method sections of a trait.
    const METHODS: &'static str = "div.methods > section";

    /// Fills the symbol and its members from the declaration after the keyword and name.
    fn fill(&self, page: &ItemPage<'_>, own: Draft) -> Reading {
        let kw = self.kind.keyword();
        let id = own.symbol.id.clone();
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
        let own = declared.apply(own, &sc);
        let (own, members) = match kw {
            "struct" => {
                let shape = if after.starts_with('{') {
                    "plain"
                } else if after.starts_with('(') {
                    "tuple"
                } else {
                    "unit"
                };
                let own = Draft {
                    extras: Extras {
                        struct_kind: Some(shape),
                        ..own.extras
                    },
                    ..own
                };
                (
                    own,
                    Found::of_members(FieldList(page.node()).fields(&sc, &id)),
                )
            }
            "union" => (
                own,
                Found::of_members(FieldList(page.node()).fields(&sc, &id)),
            ),
            "enum" => (
                own,
                Found::of_members(VariantList(page.node()).variants(&sc, &id)),
            ),
            "trait" => self.fill_trait(page, own, &sc, after, &declared.wheres),
            _ => {
                let own = match after.strip_prefix('=') {
                    Some(t) => Draft {
                        symbol: Symbol {
                            ty: Some(sc.type_ref(t.trim().trim_end_matches(';'))),
                            ..own.symbol
                        },
                        ..own
                    },
                    None => own,
                };
                (own, Found::default())
            }
        };
        let (own, impls) = if kw != "type" {
            ImplList(page.node()).apply(&sc, &id, own)
        } else {
            (own, Found::default())
        };
        Reading {
            own,
            found: Found::concat(vec![members, impls]),
        }
    }

    /// The trait case: its supertraits, its auto and unsafe markers, its provided methods, and
    /// whether it is dyn compatible.
    fn fill_trait(
        &self,
        page: &ItemPage<'_>,
        own: Draft,
        sc: &Scope<'_>,
        after: &str,
        wheres: &WhereClause,
    ) -> (Draft, Found) {
        let id = own.symbol.id.clone();
        let supertypes = Supertraits { after, wheres }.read(sc, own.symbol.supertypes);
        let modifiers = own
            .symbol
            .modifiers
            .into_iter()
            .chain(
                self.decl
                    .contains("unsafe trait")
                    .then(|| "unsafe".to_string()),
            )
            .chain(self.decl.contains("auto trait").then(|| "auto".to_string()))
            .collect();
        let members = Found::concat(
            page.node()
                .all(Self::METHODS)
                .into_iter()
                .map(|m| {
                    let provided = m.attr("id").unwrap_or("").starts_with("method.");
                    AssocItem(m).read(sc, &id, None, provided)
                })
                .collect(),
        );
        let dyn_compatible = page
            .node()
            .first(Self::DYN_INFO)
            .and_then(|d| dyn_compatibility(&d.text_without(Skip::Nothing.selectors())));
        let own = Draft {
            symbol: Symbol {
                supertypes,
                modifiers,
                ..own.symbol
            },
            extras: Extras {
                dyn_compatible,
                ..own.extras
            },
        };
        (own, members)
    }
}

/// Whether a trait's dyn-compatibility note says it is dyn compatible; none when it says neither.
fn dyn_compatibility(note: &str) -> Option<bool> {
    if note.contains("not dyn compatible") || note.contains("not object safe") {
        Some(false)
    } else if note.contains("dyn compatible") || note.contains("object safe") {
        Some(true)
    } else {
        None
    }
}

/// A `constant` or `static` item: its type and value, read from its declaration text.
struct ConstItem<'d> {
    /// The item's kind, `Constant` or `Static`.
    kind: ItemKind,
    /// The item's name.
    name: &'d str,
    /// The collapsed declaration text.
    decl: &'d str,
}

impl ConstItem<'_> {
    /// The symbol with its type and value set; a static records `static` and, when it is one,
    /// `mut`.
    fn fill(&self, scope: &Scope<'_>, sym: Symbol) -> Symbol {
        let rest = self
            .decl
            .split_once(&format!(" {}", self.name))
            .map(|x| x.1)
            .unwrap_or("");
        let body = rest.trim_start().trim_start_matches(':').trim_start();
        let (ty, value) = match Text(body).find_top(" = ") {
            Some(i) => (
                body[..i].trim().to_string(),
                Some(
                    body[i + 3..]
                        .trim()
                        .trim_end_matches(';')
                        .trim()
                        .to_string(),
                ),
            ),
            None => (body.trim().trim_end_matches(';').trim().to_string(), None),
        };
        let sym = if ty.is_empty() {
            sym
        } else {
            Symbol {
                ty: Some(scope.type_ref(&ty)),
                ..sym
            }
        };
        let sym = Symbol { value, ..sym };
        if self.kind == ItemKind::Static {
            let is_mut = self.decl.contains("static mut");
            Symbol {
                modifiers: sym
                    .modifiers
                    .into_iter()
                    .chain(["static".to_string()])
                    .chain(is_mut.then(|| "mut".to_string()))
                    .collect(),
                ..sym
            }
        } else {
            sym
        }
    }
}

#[cfg(test)]
#[path = "item_page.test.rs"]
mod tests;
