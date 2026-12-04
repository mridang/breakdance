//! Builds the snapshot from the entries the page readers produce. Each entry becomes a symbol or an
//! unresolved note in page order. Symbols whose id is claimed more than once get `~2`, `~3`... in
//! page order, and the symbols and notes are then sorted, keeping page order for equal keys.

use super::ext::Ext;
use super::model::{Relation, TsSig};
use super::signature::{ParamText, SigText, type_params};
use crate::base::html::Entry;
use crate::model::{
    Kind, Origin, Param, ParamKind, SCHEMA_VERSION, Signature, Snapshot, SourceInfo, Supertype,
    Symbol, TypeParam, TypeRef, Unresolved, Visibility,
};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::iter::once;

/// The relations a symbol's label is stored under, in the order they are stored.
const RELATIONS: [Relation; 3] = [
    Relation::InheritedFrom,
    Relation::Overwrites,
    Relation::ImplementationOf,
];

/// What one entry becomes. A `Claimed` symbol carries the id it asks for, which may get a suffix
/// once every entry is read.
enum Built {
    /// A symbol whose id is final.
    Plain(Symbol),
    /// A symbol whose id must be unique; its id is the claim.
    Claimed(Symbol),
    /// An entry that could not become a symbol.
    Note(Unresolved),
}

/// The type parameter names in reach of an entry, and the type references they resolve to.
#[derive(Clone, Default)]
struct Scope(Vec<String>);

impl Scope {
    /// The scope a declaration's own type parameters open.
    fn of(params: &[TypeParam]) -> Self {
        Self(params.iter().map(|t| t.name.clone()).collect())
    }

    /// This scope with one more declaration's type parameters added.
    fn extended(&self, params: &[TypeParam]) -> Self {
        Self(
            self.0
                .iter()
                .cloned()
                .chain(params.iter().map(|t| t.name.clone()))
                .collect(),
        )
    }

    /// A type reference to `text`, marked as a type parameter when the scope names it.
    fn type_ref(&self, text: &str) -> TypeRef {
        let origin = if self.0.iter().any(|s| s == text) {
            Origin::TypeParam
        } else {
            Origin::Unknown
        };
        TypeRef {
            text: text.to_string(),
            origin,
            target: None,
            args: vec![],
            nullable: None,
        }
    }
}

/// Where an entry goes: its name, id base, owner, visibility and modifiers.
struct Slot {
    name: String,
    base: String,
    parent: Option<String>,
    visibility: Visibility,
    modifiers: Vec<String>,
}

impl Slot {
    /// The placement of an entry; a visibility the entry does not carry is public.
    fn of(e: &Entry<TsSig>) -> Self {
        Self {
            name: e.name.clone(),
            base: e.path.clone(),
            parent: e.sig.parent.clone(),
            visibility: e.sig.visibility.unwrap_or(Visibility::Public),
            modifiers: e.sig.modifiers.clone(),
        }
    }
}

/// The read-only facts a build needs: the id of every page, which makes a link internal and a
/// label qualified.
struct Cx<'a> {
    known: &'a HashSet<String>,
}

impl Cx<'_> {
    /// The built items of one entry, then of its members in order.
    fn build(&self, e: &Entry<TsSig>, scope: &Scope) -> Vec<Built> {
        match e.kind {
            "unresolved" => vec![Built::Note(Unresolved {
                symbol: Some(e.path.clone()),
                reason: e.sig.reason.clone().unwrap_or_default(),
            })],
            "function" => self.callable(Kind::Function, e, scope).claimed(),
            "method" => self.callable(Kind::Method, e, scope).claimed(),
            "constructor" => self.callable(Kind::Constructor, e, scope).claimed(),
            "call_signature" => self
                .callable(Kind::Method, e, scope)
                .map(|s| Ext::Flag("call_signature").apply(s))
                .claimed(),
            "property" => vec![Built::Claimed(self.property(e, scope))],
            "enum_case" => vec![Built::Claimed(self.enum_member(e))],
            "index_signature" => vec![Built::Claimed(self.index_signature(e, scope))],
            "namespace" | "module" => vec![Built::Plain(self.namespace_symbol(e))],
            "variable" | "constant" | "type_alias" => {
                vec![Built::Plain(self.value_symbol(e))]
            }
            "class" | "interface" | "enum" => self.class_items(e),
            _ => vec![],
        }
    }

    /// A class, interface or enum symbol, then the built items of its members.
    fn class_items(&self, e: &Entry<TsSig>) -> Vec<Built> {
        let kind = match e.kind {
            "interface" => Kind::Interface,
            "enum" => Kind::Enum,
            _ => Kind::Class,
        };
        let type_params = tparams_of(&e.sig.sig);
        let scope = Scope::of(&type_params);
        let symbol = Symbol {
            supertypes: self.supertypes(e),
            type_params,
            ..self.page_symbol(e, kind)
        };
        once(Built::Plain(symbol))
            .chain(e.members.iter().flat_map(|m| self.build(m, &scope)))
            .collect()
    }

    /// A callable symbol, with the id it claims, when the entry has a parameter list.
    fn callable(&self, kind: Kind, e: &Entry<TsSig>, scope: &Scope) -> Option<Symbol> {
        let slot = Slot::of(e);
        let sig = &e.sig.sig;
        let params = sig.params.as_ref()?;
        let key = params
            .iter()
            .map(|q| {
                let ty = q.ty.as_deref().unwrap_or("any").replace(' ', "");
                format!("{}{ty}", if q.rest { "..." } else { "" })
            })
            .collect::<Vec<_>>()
            .join(",");
        let type_params = tparams_of(sig);
        let scope = scope.extended(&type_params);
        let signature = Signature {
            params: params.iter().map(|q| param(q, e, &scope)).collect(),
            returns: sig.ty.as_deref().map(|t| scope.type_ref(t)),
            throws: vec![],
        };
        let symbol = Symbol {
            parent: slot.parent.clone(),
            visibility: slot.visibility,
            modifiers: optional_modifiers(&slot.modifiers, sig.optional),
            type_params,
            signature: Some(signature),
            ..Symbol::new(format!("{}({key})", slot.base), kind, slot.name.clone())
        };
        Some(self.decorate(symbol, e))
    }

    /// A property, or an accessor pair merged into one, which carries `accessor`.
    fn property(&self, e: &Entry<TsSig>, scope: &Scope) -> Symbol {
        let slot = Slot::of(e);
        let symbol = Symbol {
            parent: slot.parent.clone(),
            visibility: slot.visibility,
            modifiers: optional_modifiers(&slot.modifiers, e.sig.sig.optional),
            ty: e.sig.sig.ty.as_deref().map(|t| scope.type_ref(t)),
            value: e.sig.sig.value.clone(),
            ..Symbol::new(slot.base.clone(), Kind::Property, slot.name.clone())
        };
        let symbol = match e.sig.accessor {
            Some(accessor) => Ext::Text("accessor", accessor.to_string()).apply(symbol),
            None => symbol,
        };
        self.decorate(symbol, e)
    }

    /// An enum member, whose id is its path.
    fn enum_member(&self, e: &Entry<TsSig>) -> Symbol {
        let symbol = Symbol {
            visibility: Visibility::Public,
            parent: Slot::of(e).parent,
            value: e.sig.sig.ty.clone(),
            ..Symbol::new(e.path.clone(), Kind::EnumCase, e.name.clone())
        };
        self.decorate(symbol, e)
    }

    /// An index signature, tagged `index_signature` in `ext`.
    fn index_signature(&self, e: &Entry<TsSig>, scope: &Scope) -> Symbol {
        let symbol = Symbol {
            parent: Slot::of(e).parent,
            ty: e.sig.sig.ty.as_deref().map(|t| scope.type_ref(t)),
            ..Symbol::new(e.path.clone(), Kind::Other, e.name.clone())
        };
        Ext::Text("ts_kind", "index_signature".into()).apply(symbol)
    }

    /// A namespace or module symbol, tagged with its TypeScript kind in `ext`.
    fn namespace_symbol(&self, e: &Entry<TsSig>) -> Symbol {
        Ext::Text("ts_kind", e.kind.to_string()).apply(self.page_symbol(e, Kind::Other))
    }

    /// A variable, constant or type alias symbol with its type and, except for an alias, its value.
    fn value_symbol(&self, e: &Entry<TsSig>) -> Symbol {
        let sig = &e.sig.sig;
        let type_params = tparams_of(sig);
        let scope = Scope::of(&type_params);
        let kind = match e.kind {
            "constant" => Kind::Constant,
            "variable" => Kind::Variable,
            _ => Kind::TypeAlias,
        };
        Symbol {
            type_params,
            ty: sig.ty.as_deref().map(|t| scope.type_ref(t)),
            value: if kind == Kind::TypeAlias {
                None
            } else {
                sig.value.clone()
            },
            ..self.page_symbol(e, kind)
        }
    }

    /// The symbol of a page or class, named by its path, public, placed under its owner.
    fn page_symbol(&self, e: &Entry<TsSig>, kind: Kind) -> Symbol {
        let placed = Slot::of(e);
        let symbol = Symbol {
            visibility: Visibility::Public,
            parent: placed.parent,
            modifiers: placed.modifiers,
            ..Symbol::new(e.path.clone(), kind, e.name.clone())
        };
        self.decorate(symbol, e)
    }

    /// The supertypes the entry lists; a link counts as internal when it names a known page.
    fn supertypes(&self, e: &Entry<TsSig>) -> Vec<Supertype> {
        e.sig
            .supertypes
            .iter()
            .map(|s| {
                let target = s
                    .targets
                    .iter()
                    .find(|id| self.known.contains(*id))
                    .cloned();
                Supertype {
                    relation: s.relation.clone(),
                    ty: TypeRef {
                        text: s.text.clone(),
                        origin: if target.is_some() {
                            Origin::Internal
                        } else {
                            Origin::Unknown
                        },
                        target,
                        args: vec![],
                        nullable: None,
                    },
                }
            })
            .collect()
    }

    /// An inherited or overridden label such as `Base.count` becomes `Base#count` when `Base` is
    /// one of the pages.
    fn relation_label(&self, label: &str) -> String {
        match label.rsplit_once('.') {
            Some((owner, member)) if self.known.contains(owner) => format!("{owner}#{member}"),
            _ => label.to_string(),
        }
    }

    /// The symbol with the entry's doc comment, deprecation, internal flag, annotations, location
    /// and relation labels copied onto it.
    fn decorate(&self, symbol: Symbol, e: &Entry<TsSig>) -> Symbol {
        let base = Symbol {
            docs: e.docs.clone(),
            deprecated: e.sig.deprecated.clone(),
            internal: e.sig.internal,
            annotations: dedup(&e.sig.annotations),
            location: e.sig.location.clone(),
            ..symbol
        };
        RELATIONS.iter().fold(base, |s, relation| {
            match e.sig.notes.iter().rev().find(|n| n.relation == *relation) {
                Some(note) => Ext::Text(relation.key(), self.relation_label(&note.label)).apply(s),
                None => s,
            }
        })
    }
}

/// The built items a symbol that may be absent becomes: a claimed symbol, or nothing.
trait Claimed {
    /// The symbol as a claimed item, or no item.
    fn claimed(self) -> Vec<Built>;
}

impl Claimed for Option<Symbol> {
    fn claimed(self) -> Vec<Built> {
        self.into_iter().map(Built::Claimed).collect()
    }
}

/// One parameter of a callable, with its default read from the entry's defaults.
fn param(q: &ParamText, e: &Entry<TsSig>, scope: &Scope) -> Param {
    let default = e
        .sig
        .defaults
        .iter()
        .find(|(n, _)| *n == q.name)
        .map(|(_, d)| d.clone());
    Param {
        name: q.name.clone(),
        kind: if q.rest {
            ParamKind::Variadic
        } else {
            ParamKind::Positional
        },
        ty: q.ty.as_deref().map(|t| scope.type_ref(t)),
        optional: q.optional || default.is_some(),
        default,
    }
}

/// The modifiers with `optional` added when the signature is optional and does not name it yet.
fn optional_modifiers(modifiers: &[String], optional: bool) -> Vec<String> {
    let named = modifiers.iter().any(|m| m == "optional");
    modifiers
        .iter()
        .cloned()
        .chain((optional && !named).then(|| "optional".to_string()))
        .collect()
}

/// The type parameters a signature prints.
fn tparams_of(sig: &SigText) -> Vec<TypeParam> {
    sig.tparams.as_deref().map(type_params).unwrap_or_default()
}

/// The strings without repeats, in their first-seen order.
fn dedup(items: &[String]) -> Vec<String> {
    items.iter().fold(Vec::new(), |acc, a| {
        if acc.contains(a) {
            acc
        } else {
            acc.into_iter().chain(once(a.clone())).collect()
        }
    })
}

/// The final id of every claimed item, by its index in `built`. The first item to claim an id keeps
/// it, and each later claim of the same id gets `~2`, `~3`... in page order.
fn suffixed(claims: &[Option<String>]) -> BTreeMap<usize, String> {
    let claimed: Vec<(&str, usize)> = claims
        .iter()
        .enumerate()
        .filter_map(|(i, c)| c.as_deref().map(|c| (c, i)))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    claimed
        .chunk_by(|a, b| a.0 == b.0)
        .flat_map(|group| {
            group.iter().enumerate().map(|(n, (id, i))| {
                let id = if n == 0 {
                    id.to_string()
                } else {
                    format!("{id}~{}", n + 1)
                };
                (*i, id)
            })
        })
        .collect()
}

/// The symbols and the notes, with every claimed id made unique.
fn settle(built: &[Built]) -> (Vec<Symbol>, Vec<Unresolved>) {
    let claims: Vec<Option<String>> = built
        .iter()
        .map(|b| match b {
            Built::Claimed(s) => Some(s.id.clone()),
            _ => None,
        })
        .collect();
    let ids = suffixed(&claims);
    let symbols = built
        .iter()
        .enumerate()
        .filter_map(|(i, b)| match b {
            Built::Plain(s) => Some(s.clone()),
            Built::Claimed(s) => Some(Symbol {
                id: ids.get(&i).cloned().unwrap_or_else(|| s.id.clone()),
                ..s.clone()
            }),
            Built::Note(_) => None,
        })
        .collect();
    let notes = built
        .iter()
        .filter_map(|b| match b {
            Built::Note(n) => Some(n.clone()),
            _ => None,
        })
        .collect();
    (symbols, notes)
}

/// The items sorted by key, equal keys keeping their order.
fn sorted_by<T, K: Ord>(items: Vec<T>, key: impl Fn(&T) -> K) -> Vec<T> {
    items
        .into_iter()
        .enumerate()
        .map(|(i, item)| ((key(&item), i), item))
        .collect::<BTreeMap<_, _>>()
        .into_values()
        .collect()
}

/// The package the pages name: the first title that is not the TypeDoc `Documentation` index.
fn package_of(pages: &[Vec<Entry<TsSig>>]) -> String {
    pages
        .iter()
        .find_map(|p| p[0].sig.package.as_deref())
        .filter(|t| *t != "Documentation")
        .unwrap_or_default()
        .to_string()
}

/// Builds the TypeScript snapshot from the entries of every non-empty page.
pub(crate) fn snapshot(pages: &[Vec<Entry<TsSig>>]) -> Snapshot {
    let known: HashSet<String> = pages.iter().map(|p| p[0].path.clone()).collect();
    let cx = Cx { known: &known };
    let built: Vec<Built> = pages
        .iter()
        .flatten()
        .flat_map(|object| cx.build(object, &Scope::default()))
        .collect();
    let (symbols, unresolved) = settle(&built);
    Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "typescript".into(),
        package: package_of(pages),
        source: SourceInfo {
            tool: "typedoc".into(),
            tool_version: None,
            format_version: None,
        },
        symbols: sorted_by(symbols, |s| s.id.clone()),
        unresolved: sorted_by(unresolved, |u| (u.symbol.clone(), u.reason.clone())),
    }
}

#[cfg(test)]
#[path = "convert.test.rs"]
mod tests;
