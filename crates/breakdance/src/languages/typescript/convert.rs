//! Builds the TypeScript snapshot from the pages. Each page gives its own symbol, a function page
//! one symbol per overload, and a class, interface or enum page its members, index signatures and
//! call signatures after it. Members that claim an id more than once get `~2`, `~3`... in page
//! order; the pages' own symbols keep theirs.

use super::object::{MemberType, ObjectLiteral, ObjectMember};
use super::parsers::typedoc::doc::Doc;
use super::parsers::typedoc::page::{MemberSection, Slot, TsPage};
use super::parsers::typedoc::reference::Reference;
use super::signature::SigText;
use crate::base::convert::{Ext, Scope, SnapshotBuilder};
use crate::model::{
    Kind, Location, Origin, Param, Signature, Snapshot, SourceInfo, Supertype, Symbol, TypeRef,
    Unresolved, Visibility,
};
use std::collections::{BTreeMap, BTreeSet};
use std::iter::once;

/// One conversion: the pages, and the ids they declare, which make a link internal and a
/// relation label qualified.
pub(crate) struct Conversion<'a> {
    /// The declaration pages, in input order.
    pages: &'a [TsPage],
    /// The id of every page.
    known: BTreeSet<String>,
    /// The type text of every type alias page, by the alias's name.
    aliases: BTreeMap<String, String>,
    /// The written default of each type parameter of every type alias, class and interface page
    /// that has a default, by the declaration's name, in position order. A parameter without a default is `None`.
    alias_defaults: BTreeMap<String, Vec<Option<String>>>,
    /// The re-exports and renamed exports the pages list.
    references: &'a [Reference],
}

impl<'a> Conversion<'a> {
    /// The conversion of the pages and the references the pages list.
    pub(crate) fn new(pages: &'a [TsPage], references: &'a [Reference]) -> Self {
        let known = pages.iter().map(TsPage::id).collect();
        let aliases = pages.iter().filter(|p| p.kind() == Kind::TypeAlias);
        let aliases = aliases.filter_map(|page| {
            let ty = SigText::parse(page.signature()?).ty?;
            Some((page.name().to_string(), ty))
        });
        let alias_defaults = pages
            .iter()
            .filter(|p| matches!(p.kind(), Kind::TypeAlias | Kind::Class | Kind::Interface))
            .filter_map(|page| {
                let params = page.generics().type_params();
                let defaults: Vec<Option<String>> = params
                    .iter()
                    .map(|p| p.default.as_ref().map(|d| d.text.clone()))
                    .collect();
                defaults
                    .iter()
                    .any(Option::is_some)
                    .then(|| (page.name().to_string(), defaults))
            })
            .collect();
        Self {
            pages,
            known,
            aliases: aliases.collect(),
            alias_defaults,
            references,
        }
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
        let symbols: Vec<Symbol> = self
            .pages
            .iter()
            .flat_map(|page| self.symbols(page))
            .chain(self.references.iter().flat_map(|r| self.reference(r)))
            .collect();
        let own: BTreeMap<&str, Vec<(String, Option<String>)>> = symbols
            .iter()
            .filter(|s| !s.type_params.is_empty())
            .map(|s| (s.id.as_str(), Self::scope(s)))
            .collect();
        let scoped: Vec<Symbol> = symbols
            .iter()
            .map(|s| {
                let mut scope = s
                    .parent
                    .as_deref()
                    .and_then(|p| own.get(p))
                    .cloned()
                    .unwrap_or_default();
                scope.extend(Self::scope(s));
                if scope.is_empty() {
                    return s.clone();
                }
                let value = serde_json::json!(scope);
                Ext::new().value("type_scope", value).apply(s.clone())
            })
            .collect();
        SnapshotBuilder::new("typescript", package)
            .source(source)
            .symbols(scoped.into_iter().map(|symbol| self.aliased(symbol)))
            .notes(self.pages.iter().flat_map(Self::notes))
            .keep_duplicate_notes()
            .suffix_only(Self::claimed)
            .suffix_duplicates(|s, n| format!("{}~{n}", s.id))
            .build()
    }

    /// The names and written defaults of the symbol's own type parameters.
    fn scope(symbol: &Symbol) -> Vec<(String, Option<String>)> {
        let params = symbol.type_params.iter();
        let params = params.map(|p| (p.name.clone(), p.default.as_ref().map(|d| d.text.clone())));
        params.collect()
    }

    /// The symbol with the definition of every type alias its declared types name, the alias
    /// definitions those name in turn included. The rules expand a name to its definition when
    /// they compare two types, so a narrowing to a named union is seen as one.
    fn aliased(&self, symbol: Symbol) -> Symbol {
        let texts = symbol
            .ty
            .iter()
            .chain(symbol.signature.iter().flat_map(|sig| {
                sig.returns
                    .iter()
                    .chain(sig.params.iter().filter_map(|p| p.ty.as_ref()))
            }))
            .map(|ty| ty.text.clone());
        let mut pending: Vec<String> = texts.flat_map(|t| Self::names(&t)).collect();
        let mut found: BTreeMap<String, String> = BTreeMap::new();
        let mut seen: BTreeSet<String> = BTreeSet::new();
        while let Some(name) = pending.pop() {
            if !seen.insert(name.clone()) {
                continue;
            }
            if let Some(definition) = self.aliases.get(&name) {
                pending.extend(Self::names(definition));
                found.insert(name, definition.clone());
            }
        }
        let ext = found.iter().fold(Ext::new(), |ext, (name, definition)| {
            ext.text(&format!("type_alias.{name}"), definition.clone())
        });
        let ext = seen
            .iter()
            .filter_map(|name| Some((name, self.alias_defaults.get(name)?)))
            .fold(ext, |ext, (name, defaults)| {
                ext.value(
                    &format!("type_alias_defaults.{name}"),
                    serde_json::json!(defaults),
                )
            });
        ext.apply(symbol)
    }

    /// The symbols a reference names: the declaration it refers to, under the name it is exported
    /// by, with the target's kind, type, signature and value, and its members under that name, so
    /// the target's members keep their paths. A reference to a declaration the pages lack gives
    /// none.
    fn reference(&self, reference: &Reference) -> Vec<Symbol> {
        let Some(target) = self.pages.iter().find(|p| p.name() == reference.target) else {
            return vec![];
        };
        let mut found = self.symbols(target).into_iter();
        let Some(own) = found.next() else {
            return vec![];
        };
        let from = own.id.clone();
        let name = reference.name.clone();
        let exported = Symbol {
            id: name.clone(),
            name: name.clone(),
            parent: None,
            ..Self::renamed(own, &reference.target, &name)
        };
        let members = found.map(|m| {
            let m = Self::renamed(m, &reference.target, &name);
            let id = match m.id.strip_prefix(&from) {
                Some(rest) => format!("{name}{rest}"),
                None => m.id.clone(),
            };
            let parent = m
                .parent
                .as_ref()
                .map(|p| if *p == from { name.clone() } else { p.clone() });
            Symbol { id, parent, ..m }
        });
        once(exported).chain(members).collect()
    }

    /// The symbol with every type text that names `from` as a whole word naming `to` instead, so a
    /// copy under another name writes its own type the way the exported name does.
    fn renamed(symbol: Symbol, from: &str, to: &str) -> Symbol {
        let text = |t: TypeRef| TypeRef {
            text: Self::rename_word(&t.text, from, to),
            ..t
        };
        let signature = symbol.signature.map(|sig| Signature {
            params: sig
                .params
                .into_iter()
                .map(|p| Param {
                    ty: p.ty.map(text),
                    ..p
                })
                .collect(),
            returns: sig.returns.map(text),
            throws: sig.throws,
        });
        Symbol {
            ty: symbol.ty.map(text),
            signature,
            ..symbol
        }
    }

    /// The text with each identifier equal to `from` replaced by `to`.
    fn rename_word(text: &str, from: &str, to: &str) -> String {
        let word = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
        let mut out = String::new();
        let mut current = String::new();
        for c in text.chars() {
            if word(c) {
                current.push(c);
                continue;
            }
            out.push_str(if current == from { to } else { &current });
            current.clear();
            out.push(c);
        }
        out.push_str(if current == from { to } else { &current });
        out
    }

    /// The identifiers in a type text, in order.
    fn names(text: &str) -> Vec<String> {
        let words = text.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$'));
        words
            .filter(|word| !word.is_empty())
            .map(String::from)
            .collect()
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
            Kind::Other => {
                let own = Symbol {
                    location: own.location.clone().or_else(|| self.member_location(page)),
                    ..own
                };
                vec![Ext::new().text("ts_kind", page.word()).apply(own)]
            }
            kind => page
                .signature()
                .map(|text| {
                    let sig = SigText::parse(text);
                    let type_params = page.generics().type_params();
                    let scope = Scope::of(&type_params);
                    let symbol = Symbol {
                        ty: Self::type_ref(sig.ty.as_deref(), &scope),
                        value: sig.value.filter(|_| kind != Kind::TypeAlias),
                        type_params,
                        ..own
                    };
                    let literal = sig.ty.as_deref().and_then(ObjectLiteral::parse);
                    let object = matches!(kind, Kind::Variable | Kind::Constant | Kind::TypeAlias);
                    match literal.filter(|_| object) {
                        Some(literal) => Self::object(symbol, &literal, &scope),
                        None => vec![symbol],
                    }
                })
                .unwrap_or_default(),
        }
    }

    /// The file of the first page declared inside the namespace or module, since TypeDoc prints
    /// no source for the namespace itself. It names the file only: the line is the member's.
    fn member_location(&self, page: &TsPage) -> Option<Location> {
        let inside = format!("{}.", page.id());
        let mut found = self.pages.iter().filter(|p| p.id().starts_with(&inside));
        let found = found.find_map(|p| {
            let own = p.doc().location();
            own.or_else(|| p.overloads().iter().find_map(|slot| slot.doc().location()))
        })?;
        Some(Location {
            line: None,
            ..found
        })
    }

    /// A variable or alias whose type is an object literal: the symbol without its type text
    /// (an alias keeps it, so a change to or from an object literal still compares), flagged so
    /// its group reads it as the object it is, then one symbol per member. A property
    /// is a property with its type; a function-typed member is a method with its signature.
    fn object(owner: Symbol, literal: &ObjectLiteral, scope: &Scope) -> Vec<Symbol> {
        let ty = owner.ty.clone().filter(|_| owner.kind == Kind::TypeAlias);
        let owner = Ext::new()
            .flag("object_literal", true)
            .apply(Symbol { ty, ..owner });
        let id = owner.id.clone();
        let members = literal
            .members()
            .iter()
            .map(|m| Self::object_member(&id, m, scope));
        once(owner).chain(members).collect()
    }

    /// One member of an object literal type, placed under its owner: id `owner.name`, so its path
    /// and its qualified name are the same.
    fn object_member(owner: &str, member: &ObjectMember, scope: &Scope) -> Symbol {
        let kind = match member.member {
            MemberType::Property(_) => Kind::Property,
            MemberType::Method(_) => Kind::Method,
        };
        let placed = Symbol {
            parent: Some(owner.to_string()),
            visibility: Visibility::Public,
            modifiers: Self::adding(vec![], "readonly", member.readonly),
            ..Symbol::new(
                format!("{owner}.{}", member.name),
                kind,
                member.name.as_str(),
            )
        };
        match &member.member {
            MemberType::Property(ty) => Self::property(placed, ty.clone(), member.optional, scope),
            MemberType::Method(sig) => Self::object_method(placed, sig, member.optional, scope),
        }
    }

    /// A method of an object literal type: its parameters and return type, `optional` when its
    /// name is marked so.
    fn object_method(placed: Symbol, sig: &SigText, optional: bool, scope: &Scope) -> Symbol {
        let params = sig.params.iter().flatten().map(|p| Param {
            ty: p.ty.clone().map(|t| scope.mark(t)),
            ..p.clone()
        });
        let signature = Signature {
            params: params.collect(),
            returns: Self::type_ref(sig.ty.as_deref(), scope),
            throws: vec![],
        };
        Symbol {
            modifiers: Self::adding(placed.modifiers.clone(), "optional", optional),
            signature: Some(signature),
            type_params: sig.type_params(),
            ..placed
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
            modifiers: Self::adding(
                Self::adding(vec![], "abstract", page.labels().has("Abstract")),
                "const",
                page.kind() == Kind::Enum && page.labels().has("Const"),
            ),
            supertypes: self.supertypes(page),
            type_params,
            ..self.page(page)
        };
        let members = page.members().into_iter();
        let members = members.flat_map(|m| self.member(m, &scope));
        let index = page.index_signatures().into_iter().filter_map(|sig| {
            let key = sig.index_key.as_deref()?;
            let ty = key.split_once(':').map(|(_, t)| t.trim().replace(' ', ""));
            let ty = ty.unwrap_or("any".into());
            let symbol = Symbol {
                parent: Some(page.id()),
                visibility: Visibility::Public,
                ty: Self::type_ref(sig.ty.as_deref(), &scope),
                ..Symbol::new(
                    format!("{}#[{ty}]", page.id()),
                    Kind::Property,
                    format!("[{ty}]"),
                )
            };
            Some(Ext::new().text("ts_kind", "index_signature").apply(symbol))
        });
        let interface = page.kind() == Kind::Interface;
        let calls = page.call_signatures().into_iter().filter(|_| interface);
        let calls = calls.filter_map(|(sig, location)| {
            let placed = Symbol {
                parent: Some(page.id()),
                visibility: Visibility::Public,
                ..Symbol::new(format!("{}#()", page.id()), Kind::Method, "()")
            };
            let symbol = self.callable(placed, &sig, None, &scope)?;
            let symbol = Symbol { location, ..symbol };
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
        // A constructor cannot declare type parameters: TypeDoc prints the class's own after
        // `new`, and the class symbol already carries them.
        let type_params = if placed.kind == Kind::Constructor {
            Vec::new()
        } else {
            sig.type_params()
        };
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
