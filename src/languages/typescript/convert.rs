//! Builds the TypeScript snapshot from the pages. Each page gives its own symbol, a function page
//! one symbol per overload, and a class, interface or enum page its members, index signatures and
//! call signatures after it. Members that claim an id more than once get `~2`, `~3`... in page
//! order; the pages' own symbols keep theirs.

use super::doc::Doc;
use super::page::{MemberSection, Slot, TsPage};
use super::signature::SigText;
use crate::base::convert::{Ext, Scope, SnapshotBuilder};
use crate::model::{
    Kind, Origin, Param, Signature, Snapshot, SourceInfo, Supertype, Symbol, TypeRef, Unresolved,
    Visibility,
};
use std::collections::BTreeSet;
use std::iter::once;

/// One conversion: the pages, and the ids they declare, which make a link internal and a
/// relation label qualified.
pub(crate) struct Conversion<'a> {
    /// The declaration pages, in input order.
    pages: &'a [TsPage],
    /// The id of every page.
    known: BTreeSet<String>,
}

impl<'a> Conversion<'a> {
    /// The conversion of the pages.
    pub(crate) fn new(pages: &'a [TsPage]) -> Self {
        let known = pages.iter().map(TsPage::id).collect();
        Self { pages, known }
    }

    /// The snapshot of the pages. The package is the first package a page links to, unless
    /// that is TypeDoc's `Documentation` index.
    pub(crate) fn snapshot(&self) -> Snapshot {
        let package = self.pages.iter().find_map(TsPage::package);
        let package = package.filter(|p| *p != "Documentation").unwrap_or("");
        let source = SourceInfo {
            tool: "typedoc".into(),
            tool_version: None,
            format_version: None,
        };
        SnapshotBuilder::new("typescript", package)
            .source(source)
            .symbols(self.pages.iter().flat_map(|page| self.symbols(page)))
            .notes(self.pages.iter().flat_map(Self::notes))
            .keep_duplicate_notes()
            .suffix_only(Self::claimed)
            .suffix_duplicates(|s, n| format!("{}~{n}", s.id))
            .build()
    }

    /// True for a member symbol, whose id is suffixed when it repeats one.
    fn claimed(s: &Symbol) -> bool {
        let members = [
            Kind::Function,
            Kind::Method,
            Kind::Constructor,
            Kind::Property,
        ];
        members.contains(&s.kind)
            || s.kind == Kind::EnumCase
            || s.ext.get("ts_kind").is_some_and(|k| k == "index_signature")
    }

    /// The notes of a page: a value page without a signature, and on a class, interface or enum
    /// page a member without a name and an index signature without a key.
    fn notes(page: &TsPage) -> Vec<Unresolved> {
        let unsigned = page.is_value() && page.signature().is_none();
        let typed = page.is_type();
        let unnamed = page.members().into_iter().filter(|m| m.name().is_empty());
        let keyless = page.index_signatures().into_iter();
        let keyless = keyless.filter(|sig| sig.index_key.is_none());
        let reasons = once("page has no declaration signature")
            .filter(|_| unsigned)
            .chain(unnamed.map(|_| "member without a name").filter(|_| typed))
            .chain(
                keyless
                    .map(|_| "index signature without a key")
                    .filter(|_| typed),
            );
        reasons
            .map(|reason| Unresolved {
                symbol: Some(page.id()),
                reason: reason.into(),
            })
            .collect()
    }

    /// The symbols of a page, in page order.
    fn symbols(&self, page: &TsPage) -> Vec<Symbol> {
        if page.is_type() {
            return self.typed(page);
        }
        let own = self.page(page);
        match page.kind() {
            Kind::Function => page
                .overloads()
                .into_iter()
                .filter_map(|slot| self.signed(own.clone(), slot, &Scope::default()))
                .collect(),
            Kind::Other => vec![Ext::new().text("ts_kind", page.word()).apply(own)],
            kind => page
                .signature()
                .map(|text| {
                    let sig = SigText::parse(text);
                    let type_params = page.generics().type_params();
                    Symbol {
                        ty: Self::type_ref(sig.ty.as_deref(), &Scope::of(&type_params)),
                        value: sig.value.filter(|_| kind != Kind::TypeAlias),
                        type_params,
                        ..own
                    }
                })
                .into_iter()
                .collect(),
        }
    }

    /// The symbol of a page itself: public, under its owner, with its doc comment.
    fn page(&self, page: &TsPage) -> Symbol {
        let symbol = Symbol {
            visibility: Visibility::Public,
            parent: page.parent(),
            ..Symbol::new(page.id(), page.kind(), page.name())
        };
        self.decorate(symbol, page.doc())
    }

    /// A class, interface or enum with its type parameters, supertypes and `abstract` label, then
    /// its members, its index signatures and, for an interface, its call signatures.
    fn typed(&self, page: &TsPage) -> Vec<Symbol> {
        let type_params = page.generics().type_params();
        let scope = Scope::of(&type_params);
        let own = Symbol {
            modifiers: Self::adding(vec![], "abstract", page.labels().has("Abstract")),
            supertypes: self.supertypes(page),
            type_params,
            ..self.page(page)
        };
        let members = page.members().into_iter();
        let members = members.flat_map(|m| self.member(m, &scope));
        let index = page.index_signatures().into_iter().filter_map(|sig| {
            let key = sig.index_key.as_deref()?;
            let ty = key.split_once(':').map(|(_, t)| t.trim().replace(' ', ""));
            let id = format!("{}#[{}]", page.id(), ty.as_deref().unwrap_or("any"));
            let symbol = Symbol {
                parent: Some(page.id()),
                ty: Self::type_ref(sig.ty.as_deref(), &scope),
                ..Symbol::new(id, Kind::Other, format!("[{key}]"))
            };
            Some(Ext::new().text("ts_kind", "index_signature").apply(symbol))
        });
        let interface = page.kind() == Kind::Interface;
        let calls = page.call_signatures().into_iter().filter(|_| interface);
        let calls = calls.filter_map(|sig| {
            let placed = Symbol {
                parent: Some(page.id()),
                visibility: Visibility::Public,
                ..Symbol::new(format!("{}#()", page.id()), Kind::Method, "()")
            };
            let symbol = self.callable(placed, &sig, None, &scope)?;
            Some(Ext::new().flag("call_signature", true).apply(symbol))
        });
        once(own).chain(members).chain(index).chain(calls).collect()
    }

    /// The supertypes a page lists; a link counts as internal when it names a known page.
    fn supertypes(&self, page: &TsPage) -> Vec<Supertype> {
        let listed = page.supertypes().into_iter();
        listed
            .map(|s| {
                let target = s.targets().find(|t| self.known.contains(*t));
                let ty = TypeRef {
                    origin: target.map_or(Origin::Unknown, |_| Origin::Internal),
                    target: target.map(String::from),
                    ..TypeRef::text(s.text())
                };
                Supertype {
                    relation: s.0.into(),
                    ty,
                }
            })
            .collect()
    }

    /// The symbols of a member section: one per signature, then one property for its getter and
    /// setter. A member without a name has none.
    fn member(&self, m: MemberSection<'_>, scope: &Scope) -> Vec<Symbol> {
        if m.name().is_empty() {
            return vec![];
        }
        let placed = |kind: Kind| Symbol {
            parent: Some(m.owner()),
            visibility: m.visibility(),
            modifiers: m.labels().modifiers(),
            ..Symbol::new(m.base(), kind, m.name())
        };
        let (accessors, plain): (Vec<Slot>, Vec<Slot>) =
            m.slots().into_iter().partition(Slot::is_accessor);
        let plain = plain.into_iter().filter_map(|slot| match slot.role() {
            "enum_case" => {
                let id = format!("{}.{}", m.owner(), m.name());
                let symbol = Symbol {
                    visibility: Visibility::Public,
                    parent: Some(m.owner()),
                    value: slot.sig().ty,
                    ..Symbol::new(id, Kind::EnumCase, m.name())
                };
                Some(self.decorate(symbol, slot.doc()))
            }
            "property" => {
                let sig = slot.sig();
                let property = Self::property(placed(Kind::Property), sig.ty, sig.optional, scope);
                let property = Symbol {
                    value: sig.value,
                    ..property
                };
                Some(self.decorate(property, slot.doc()))
            }
            "constructor" => self.signed(placed(Kind::Constructor), slot, scope),
            _ => self.signed(placed(Kind::Method), slot, scope),
        });
        let get = accessors.iter().find(|s| s.class() == Some(Slot::GET));
        let set = accessors.iter().find(|s| s.class() == Some(Slot::SET));
        let merged = get.or(set).map(|src| {
            let set_type = || Some(set?.sig().params?.first()?.ty.clone()?.text);
            let ty = get.and_then(|g| g.sig().ty).or_else(set_type);
            let accessor = match (get, set) {
                (Some(_), Some(_)) => "get/set",
                (Some(_), None) => "get",
                _ => "set",
            };
            let placed = placed(Kind::Property);
            let placed = Symbol {
                modifiers: Self::adding(placed.modifiers.clone(), "readonly", set.is_none()),
                ..placed
            };
            let property = Self::property(placed, ty, false, scope);
            self.decorate(
                Ext::new().text("accessor", accessor).apply(property),
                src.doc(),
            )
        });
        plain.chain(merged).collect()
    }

    /// A property of the type, `optional` when it is marked so.
    fn property(placed: Symbol, ty: Option<String>, optional: bool, scope: &Scope) -> Symbol {
        Symbol {
            modifiers: Self::adding(placed.modifiers.clone(), "optional", optional),
            ty: Self::type_ref(ty.as_deref(), scope),
            ..placed
        }
    }

    /// The callable a slot's signature gives, with its doc comment.
    fn signed(&self, placed: Symbol, slot: Slot<'_>, scope: &Scope) -> Option<Symbol> {
        let symbol = self.callable(placed, &slot.sig(), Some(slot), scope)?;
        Some(self.decorate(symbol, slot.doc()))
    }

    /// A callable from its placed symbol, when the signature has a parameter list: its id takes
    /// the parameter types, its parameters their defaults from `slot`, and its own type
    /// parameters join the outer scope.
    fn callable(
        &self,
        placed: Symbol,
        sig: &SigText,
        slot: Option<Slot<'_>>,
        outer: &Scope,
    ) -> Option<Symbol> {
        let params = sig.params.as_ref()?;
        let type_params = sig.type_params();
        let scope = outer.extended(&type_params);
        let params = params.iter().map(|p| {
            let default = slot.and_then(|s| s.default_of(&p.name));
            Param {
                ty: p.ty.clone().map(|t| scope.mark(t)),
                optional: p.optional || default.is_some(),
                default,
                ..p.clone()
            }
        });
        let signature = Signature {
            params: params.collect(),
            returns: Self::type_ref(sig.ty.as_deref(), &scope),
            throws: vec![],
        };
        Some(Symbol {
            id: format!("{}({})", placed.id, sig.key()),
            modifiers: Self::adding(placed.modifiers.clone(), "optional", sig.optional),
            signature: Some(signature),
            type_params,
            ..placed
        })
    }

    /// The modifiers with `word` added at the end when `on` holds and they do not name it yet.
    fn adding(modifiers: Vec<String>, word: &str, on: bool) -> Vec<String> {
        let add = on && !modifiers.iter().any(|m| m == word);
        modifiers
            .into_iter()
            .chain(add.then(|| word.to_string()))
            .collect()
    }

    /// A reference to type text, marked as a type parameter when the scope names it.
    fn type_ref(text: Option<&str>, scope: &Scope) -> Option<TypeRef> {
        text.map(|t| scope.mark(TypeRef::text(t)))
    }

    /// The symbol with the doc comment's text, deprecation, flags, annotations and location, and
    /// the label of each relation its notes name. A label `Base.count` becomes `Base#count` when
    /// `Base` is a page.
    fn decorate(&self, symbol: Symbol, doc: Doc<'_>) -> Symbol {
        let ext = doc
            .notes()
            .into_iter()
            .fold(Ext::new(), |ext, (key, label)| {
                let owned = label
                    .rsplit_once('.')
                    .filter(|(o, _)| self.known.contains(*o));
                ext.text(
                    key,
                    owned.map_or(label.to_string(), |(o, m)| format!("{o}#{m}")),
                )
            });
        ext.apply(Symbol {
            docs: doc.text(),
            deprecated: doc.deprecated(),
            internal: doc.internal(),
            annotations: doc.annotations(),
            location: doc.location(),
            ..symbol
        })
    }
}

#[cfg(test)]
#[path = "convert.test.rs"]
mod tests;
