//! The member readers of an item page: the fields of a struct or union, the variants of an enum,
//! the associated items of a trait or impl, and the impl blocks a type's page lists.

use super::model::{Draft, Extras, Found, ImplScope, Stripped, TraitImpl};
use super::read::{Skip, deprecated_of, docblock_of, where_of};
use super::signature::{Callable, Declared, Generic, ImplHeader, Scope, Text, WhereClause};
use crate::base::html::Node;
use crate::model::{Kind, Supertype, Symbol, Visibility};

/// The page's root, read for its struct and union fields.
pub(crate) struct FieldList<'a>(pub(crate) Node<'a>);

impl FieldList<'_> {
    /// Each field's element, which carries its name in its id.
    const FIELD: &'static str = "span.structfield";
    /// The code element that holds a field's `name: Type`.
    const CODE: &'static str = "code";

    /// One field per `span.structfield` that has a code element, in document order.
    pub(crate) fn fields(&self, sc: &Scope<'_>, path: &str) -> Vec<Draft> {
        self.0
            .all(Self::FIELD)
            .into_iter()
            .filter_map(|s| {
                let fname = s
                    .attr("id")
                    .unwrap_or("")
                    .strip_prefix("structfield.")
                    .unwrap_or("")
                    .to_string();
                let code = s.first(Self::CODE)?;
                let text = code.text_without(Skip::Chrome.selectors());
                let ty = Text(&text).split_colon().map_or(text.clone(), |(_, t)| t);
                let symbol = Symbol {
                    parent: Some(path.to_string()),
                    visibility: Visibility::Public,
                    ty: Some(sc.type_ref(&ty)),
                    docs: docblock_of(s),
                    deprecated: deprecated_of(s),
                    ..Symbol::new(format!("{path}.{fname}"), Kind::Field, fname)
                };
                Some(Draft::new(symbol))
            })
            .collect()
    }
}

/// The page's root, read for its variants.
pub(crate) struct VariantList<'a>(pub(crate) Node<'a>);

impl VariantList<'_> {
    /// Each variant's section, which carries its name in its id.
    const VARIANT: &'static str = "section.variant";
    /// The heading of a variant, which carries its discriminant or tuple fields.
    const HEAD: &'static str = "h3.code-header";
    /// The block of a struct variant's fields.
    const SUB_BLOCK: &'static str = "div.sub-variant";
    /// A struct variant's field code element.
    const SUB_FIELD: &'static str = ".sub-variant-field code";

    /// The variants and their fields: a tuple variant's fields come before it, and the struct
    /// fields of every variant come after all the variants.
    pub(crate) fn variants(&self, sc: &Scope<'_>, path: &str) -> Vec<Draft> {
        let per_variant: Vec<Vec<Draft>> = self
            .0
            .all(Self::VARIANT)
            .into_iter()
            .map(|v| variant(v, sc, path))
            .collect();
        per_variant
            .into_iter()
            .flatten()
            .chain(self.sub_fields(sc, path))
            .collect()
    }

    /// The struct fields of each `div.sub-variant` block named `variant.<name>.fields`.
    fn sub_fields(&self, sc: &Scope<'_>, path: &str) -> Vec<Draft> {
        self.0
            .all(Self::SUB_BLOCK)
            .into_iter()
            .flat_map(|block| {
                let bid = block.attr("id").unwrap_or("");
                let vname = bid
                    .strip_prefix("variant.")
                    .and_then(|x| x.strip_suffix(".fields"))
                    .map(str::to_string);
                let Some(vname) = vname else {
                    return vec![];
                };
                let id = format!("{path}::{vname}");
                block
                    .all(Self::SUB_FIELD)
                    .into_iter()
                    .filter_map(|code| {
                        let text = code.text_without(Skip::Chrome.selectors());
                        let (name, ty) = Text(&text).split_colon()?;
                        let symbol = Symbol {
                            parent: Some(id.clone()),
                            visibility: Visibility::Public,
                            ty: Some(sc.type_ref(&ty)),
                            ..Symbol::new(format!("{id}.{name}"), Kind::Field, name)
                        };
                        Some(Draft::new(symbol))
                    })
                    .collect()
            })
            .collect()
    }
}

/// One variant: its tuple fields, each as a field of the variant, then the variant itself.
fn variant(v: Node<'_>, sc: &Scope<'_>, path: &str) -> Vec<Draft> {
    let vname = v
        .attr("id")
        .unwrap_or("")
        .strip_prefix("variant.")
        .unwrap_or("")
        .to_string();
    let head = v
        .first(VariantList::HEAD)
        .map(|h| h.text_without(Skip::Chrome.selectors()))
        .unwrap_or_default();
    let id = format!("{path}::{vname}");
    let symbol = Symbol {
        parent: Some(path.to_string()),
        visibility: Visibility::Public,
        docs: docblock_of(v),
        value: Text(&head)
            .find_top(" = ")
            .map(|i| head[i + 3..].trim().to_string()),
        ..Symbol::new(id.clone(), Kind::EnumCase, vname)
    };
    let tuple = head
        .find('(')
        .and_then(|open| Text(&head).matching(open).map(|close| (open, close)));
    let pieces: Vec<String> = tuple
        .map(|(open, close)| Text(&head[open + 1..close]).split_top(','))
        .unwrap_or_default();
    let fields = pieces
        .iter()
        .enumerate()
        .filter(|(_, ty)| ty.as_str() != "_")
        .map(|(i, ty)| {
            let symbol = Symbol {
                parent: Some(id.clone()),
                visibility: Visibility::Public,
                ty: Some(sc.type_ref(ty)),
                ..Symbol::new(format!("{id}.{i}"), Kind::Field, i.to_string())
            };
            Draft::new(symbol)
        });
    let positions: Vec<usize> = pieces
        .iter()
        .enumerate()
        .filter(|(_, ty)| ty.as_str() == "_")
        .map(|(i, _)| i)
        .collect();
    let extras = if positions.is_empty() {
        Extras::default()
    } else {
        Extras {
            stripped: Stripped {
                fields: true,
                variants: false,
                positions,
            },
            ..Extras::default()
        }
    };
    fields.chain([Draft { symbol, extras }]).collect()
}

/// One `section` element of an impl or trait, whose id names the item.
pub(crate) struct AssocItem<'a>(pub(crate) Node<'a>);

impl AssocItem<'_> {
    /// The heading that holds the item's signature.
    const HEADING: &'static str = "h4.code-header";

    /// Reads the item. `ext` is the impl block a member of an impl belongs to; `provided` marks a
    /// trait's default method. A signature that does not parse is a gap.
    pub(crate) fn read(
        &self,
        sc: &Scope<'_>,
        path: &str,
        ext: Option<&ImplScope>,
        provided: bool,
    ) -> Found {
        let mid = self.0.attr("id").unwrap_or("");
        let name_part = mid.split_once('.').map_or(mid, |x| x.1).to_string();
        let Some(h4) = self.0.first(Self::HEADING) else {
            return Found::default();
        };
        let text = h4.text_without(Skip::Where.selectors());
        let owner = format!("{path}::{name_part}");
        let draft = if mid.starts_with("associatedtype.") {
            AssocType(&text).draft(path, sc)
        } else if mid.starts_with("associatedconstant.") {
            AssocConst(&text).draft(path, sc)
        } else {
            match Callable::parse(&text) {
                Some(c) => fn_draft(c, where_of(h4), path, sc),
                None => return Found::gap(&owner, "member signature not parsed"),
            }
        };
        let symbol = Symbol {
            parent: Some(path.to_string()),
            visibility: Visibility::Public,
            modifiers: draft
                .symbol
                .modifiers
                .iter()
                .cloned()
                .chain(provided.then(|| "default".to_string()))
                .collect(),
            docs: docblock_of(self.0),
            deprecated: deprecated_of(self.0),
            ..draft.symbol
        };
        Found::member(Draft {
            symbol,
            extras: Extras {
                impl_scope: ext.cloned(),
                ..draft.extras
            },
        })
    }
}

/// A function or method draft: its signature and its generics, read from the heading's text.
fn fn_draft(c: Callable, wheres: String, path: &str, sc: &Scope<'_>) -> Draft {
    let msc = sc.with(&Generic::names(&c.generics));
    let draft = Draft::new(Symbol::new(
        format!("{path}::{}", c.name),
        Kind::Function,
        c.name.clone(),
    ));
    let draft = c.apply(draft, &msc);
    Declared {
        gens: c.generics,
        wheres: WhereClause(wheres),
    }
    .apply(draft, &msc)
}

/// The declaration text of an associated type (`type Item: Clone + Debug = u8;`).
pub(crate) struct AssocType<'s>(pub(crate) &'s str);

impl AssocType<'_> {
    /// The draft at `path`: its bounds, or its aliased type when it has `=`.
    pub(crate) fn draft(&self, path: &str, sc: &Scope<'_>) -> Draft {
        let body = self
            .0
            .trim_start_matches("type ")
            .trim_end_matches(';')
            .trim();
        let name = Text(body).ident();
        let after = body[name.len()..].trim_start();
        let draft = Draft::new(Symbol::new(
            format!("{path}::{name}"),
            Kind::TypeAlias,
            name,
        ));
        if let Some(b) = after.strip_prefix(':') {
            Draft {
                extras: Extras {
                    assoc_bounds: Some(Text(b).split_top('+')),
                    ..draft.extras
                },
                ..draft
            }
        } else if let Some(t) = after.strip_prefix('=') {
            Draft {
                symbol: Symbol {
                    ty: Some(sc.type_ref(t.trim())),
                    ..draft.symbol
                },
                ..draft
            }
        } else {
            draft
        }
    }
}

/// The declaration text of an associated constant (`const N: usize = 3;`).
pub(crate) struct AssocConst<'s>(pub(crate) &'s str);

impl AssocConst<'_> {
    /// The draft at `path`: its type and, when given, its value.
    pub(crate) fn draft(&self, path: &str, sc: &Scope<'_>) -> Draft {
        let body = self
            .0
            .trim_start_matches("const ")
            .trim_end_matches(';')
            .trim();
        let name = Text(body).ident();
        let after = body[name.len()..].trim_start();
        let rest = after.strip_prefix(':').unwrap_or(after).trim();
        let (ty, value) = match Text(rest).find_top(" = ") {
            Some(i) => (rest[..i].trim(), Some(rest[i + 3..].trim().to_string())),
            None => (rest, None),
        };
        let symbol = Symbol {
            ty: (!ty.is_empty()).then(|| sc.type_ref(ty)),
            value,
            ..Symbol::new(format!("{path}::{name}"), Kind::Constant, name)
        };
        Draft::new(symbol)
    }
}

/// A `section.impl` element: one impl block on a type's page.
#[derive(Clone, Copy)]
pub(crate) struct ImplBlock<'a>(pub(crate) Node<'a>);

impl<'a> ImplBlock<'a> {
    /// The heading that holds the impl's header.
    const HEADING: &'static str = "h3.code-header";
    /// The members of an impl whose members sit in the `details` that wraps the block.
    const DETAILS_MEMBERS: &'static str = ".impl-items section.method, \
        .impl-items section.associatedtype, .impl-items section.associatedconstant";
    /// The members of an impl whose `.impl-items` block follows the block.
    const MEMBERS: &'static str =
        "section.method, section.associatedtype, section.associatedconstant";

    /// The heading element of the block, if it has one.
    fn heading(&self) -> Option<Node<'a>> {
        self.0.first(Self::HEADING)
    }

    /// The header as written, without its where-clause; none when the block has no heading.
    pub(crate) fn header(&self) -> Option<String> {
        self.heading()
            .map(|h| h.text_without(Skip::Where.selectors()))
    }

    /// The member sections of the block. rustdoc wraps each impl in a `details` whose
    /// `.impl-items` block holds the members, so they are not descendants of the block itself.
    fn members(&self) -> Vec<Node<'a>> {
        match self
            .0
            .ancestors()
            .into_iter()
            .find(|a| a.tag() == "details")
        {
            Some(d) => d.all(Self::DETAILS_MEMBERS),
            None => self
                .0
                .next_siblings()
                .into_iter()
                .find(|a| a.has_class("impl-items"))
                .map(|items| items.all(Self::MEMBERS))
                .unwrap_or_default(),
        }
    }

    /// The members of an inherent impl, read as members of the type at `path`.
    fn inherent(&self, sc: &Scope<'_>, path: &str) -> Found {
        let Some(h3) = self.heading() else {
            return Found::default();
        };
        let hdr = ImplHeader::parse(&h3.text_without(Skip::Where.selectors()));
        let isc = sc.with(&Generic::names(&Generic::list(&hdr.generics)));
        let scope = ImplScope {
            ty: hdr.rest,
            generics: hdr.generics,
            wheres: where_of(h3),
        };
        Found::concat(
            self.members()
                .into_iter()
                .map(|m| AssocItem(m).read(&isc, path, Some(&scope), false))
                .collect(),
        )
    }

    /// The trait this block implements, as a supertype and as its trait implementation entry;
    /// none when the header names no trait.
    fn trait_impl(&self, sc: &Scope<'_>) -> Option<(Supertype, TraitImpl)> {
        let h3 = self.heading()?;
        let hdr = ImplHeader::parse(&h3.text_without(Skip::Where.selectors()));
        let negative = hdr.rest.starts_with('!');
        let rest = hdr.rest.trim_start_matches('!').trim_start();
        let i = Text(rest).find_top(" for ")?;
        let trait_text = rest[..i].trim().to_string();
        let isc = sc.with(&Generic::names(&Generic::list(&hdr.generics)));
        let supertype = Supertype {
            relation: if negative {
                "not_implements"
            } else {
                "implements"
            }
            .into(),
            ty: isc.type_ref(&trait_text),
        };
        let items = self
            .members()
            .into_iter()
            .map(|m| {
                m.attr("id")
                    .unwrap_or("")
                    .split_once('.')
                    .map_or(String::new(), |x| x.1.to_string())
            })
            .collect();
        let entry = TraitImpl {
            trait_text,
            generics: hdr.generics,
            wheres: where_of(h3),
            items,
        };
        Some((supertype, entry))
    }
}

/// The impl lists of an item page, read from the page's root.
pub(crate) struct ImplList<'a>(pub(crate) Node<'a>);

impl ImplList<'_> {
    /// The inherent impls listed on the page.
    const INHERENT: &'static str = "#implementations-list section.impl";
    /// The trait impls listed on the page.
    const TRAIT: &'static str = "#trait-implementations-list section.impl";
    /// The auto-trait impls listed on the page.
    const AUTO: &'static str = "#synthetic-implementations-list section.impl";
    /// The blanket impls listed on the page.
    const BLANKET: &'static str = "#blanket-implementations-list section.impl";

    /// The draft with the trait impls and supertypes added, and the members of the inherent
    /// impls as found members.
    pub(crate) fn apply(&self, sc: &Scope<'_>, path: &str, draft: Draft) -> (Draft, Found) {
        let inherent = Found::concat(
            self.0
                .all(Self::INHERENT)
                .into_iter()
                .map(|sec| ImplBlock(sec).inherent(sc, path))
                .collect(),
        );
        let (supers, trait_impls): (Vec<Supertype>, Vec<TraitImpl>) = self
            .0
            .all(Self::TRAIT)
            .into_iter()
            .filter_map(|sec| ImplBlock(sec).trait_impl(sc))
            .unzip();
        let supertypes = draft.symbol.supertypes.into_iter().chain(supers).collect();
        let own = Draft {
            symbol: Symbol {
                supertypes,
                ..draft.symbol
            },
            extras: Extras {
                trait_impls,
                auto_traits: self.auto_traits(),
                blanket_impls: self
                    .0
                    .all(Self::BLANKET)
                    .into_iter()
                    .filter_map(|s| ImplBlock(s).header())
                    .collect(),
                ..draft.extras
            },
        };
        (own, inherent)
    }

    /// The traits of the auto-trait impls, as written.
    fn auto_traits(&self) -> Vec<String> {
        self.0
            .all(Self::AUTO)
            .into_iter()
            .filter_map(|sec| {
                let header = ImplBlock(sec).header()?;
                let rest = ImplHeader::parse(&header).rest;
                let i = Text(&rest).find_top(" for ")?;
                Some(rest[..i].trim().to_string())
            })
            .collect()
    }
}
