//! Builds the Ruby snapshot from the namespaces of the pages. Each namespace gives its own symbol
//! and its constants, each method block a method under its name and under each alias, and each
//! attribute block a property; symbols that share an id are folded in page order. Aliases then
//! point at the methods they name, nested symbols take their namespace as parent, an internal
//! namespace makes everything inside it internal, each symbol without a location of its own takes
//! its namespace's file, and each symbol lists what HTML lacks for it.

use super::doc::Doc;
use super::parser::Generator;
use super::parsers::yard::page::{Block, Constant, Namespace};
use super::types::Types;
use crate::base::convert::{Ext, SnapshotBuilder};
use crate::model::{
    Kind, Location, Param, ParamKind, Signature, Snapshot, SourceInfo, Supertype, Symbol, TypeRef,
    Unresolved, Visibility,
};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::iter::{once, successors};

/// A step of the namespace phase: a page's own record, or one of its constants.
#[derive(Clone, Copy)]
enum Named<'a> {
    /// A class or module page, merged into the symbol already under its id.
    Namespace(&'a Namespace),
    /// A constant, which replaces the symbol under its id.
    Constant(&'a Namespace, Constant<'a>),
}

/// One conversion: the namespaces kept, and the type reader their ids make.
pub(crate) struct Conversion<'a> {
    /// The namespaces that are not spec, test or vendor code, in page order.
    namespaces: Vec<&'a Namespace>,
    /// Reads type text against the kept namespaces' ids.
    types: Types,
}

impl<'a> Conversion<'a> {
    /// The `ext` key that marks a location whose file is derived from the namespace's name.
    const DERIVED: &'static str = "location.derived";

    /// The conversion of the namespaces the pages document.
    pub(crate) fn new(namespaces: &'a [Namespace]) -> Self {
        let kept: Vec<&Namespace> = namespaces.iter().filter(|ns| Self::kept(ns)).collect();
        Self {
            types: Types::new(kept.iter().map(|ns| ns.id().to_string())),
            namespaces: kept,
        }
    }

    /// True for a namespace outside spec, test and vendor files and the RSpec and Minitest roots.
    fn kept(ns: &Namespace) -> bool {
        let file = ns.file().unwrap_or("").trim_start_matches("./");
        let noisy = ["spec", "test", "vendor"]
            .iter()
            .any(|d| file.starts_with(&format!("{d}/")) || file.contains(&format!("/{d}/")));
        !noisy && !matches!(ns.id().split("::").next(), Some("RSpec" | "Minitest"))
    }

    /// The snapshot of the namespaces, with `source` as its source and `notes` among its notes. The
    /// `generator` says which of the HTML's own gaps each symbol records.
    pub(crate) fn snapshot(
        &self,
        generator: Generator,
        source: SourceInfo,
        notes: Vec<Unresolved>,
    ) -> Snapshot {
        let methods = self.methods();
        let defined: BTreeSet<String> = methods.keys().cloned().collect();
        let symbols: BTreeMap<String, Symbol> = self
            .named()
            .into_iter()
            .chain(methods)
            .chain(self.attributes())
            .collect();
        let (symbols, unresolved) = self
            .aliases()
            .into_iter()
            .fold((symbols, vec![]), |done, alias| {
                Self::alias(done, &defined, alias)
            });
        SnapshotBuilder::new("ruby", self.types.package())
            .source(source)
            .symbols(
                Self::located(Self::settled(symbols))
                    .into_values()
                    .map(|symbol| Self::lacking(symbol, generator)),
            )
            .notes(notes.into_iter().chain(unresolved))
            .keep_duplicate_notes()
            .build()
    }

    /// The items grouped by key: each group in the order its items came, the groups by key.
    fn grouped<T: Clone>(items: impl Iterator<Item = (String, T)>) -> Vec<(String, Vec<T>)> {
        let sorted: Vec<((String, usize), T)> = items
            .enumerate()
            .map(|(at, (key, item))| ((key, at), item))
            .collect::<BTreeMap<_, _>>()
            .into_iter()
            .collect();
        sorted
            .chunk_by(|a, b| a.0.0 == b.0.0)
            .map(|run| {
                (
                    run[0].0.0.clone(),
                    run.iter().map(|(_, t)| t.clone()).collect(),
                )
            })
            .collect()
    }

    /// The namespace and constant symbols: each id's steps folded in page order.
    fn named(&self) -> BTreeMap<String, Symbol> {
        let steps = self.namespaces.iter().flat_map(|ns| {
            once((ns.id().to_string(), Named::Namespace(ns))).chain(
                ns.constants()
                    .into_iter()
                    .map(|c| (format!("{}::{}", ns.id(), c.name), Named::Constant(ns, c))),
            )
        });
        Self::grouped(steps)
            .into_iter()
            .map(|(id, steps)| {
                let symbol = steps.into_iter().fold(None, |prev, step| {
                    Some(match step {
                        Named::Namespace(ns) => self.namespace(ns, prev),
                        Named::Constant(ns, c) => Self::constant(ns, c),
                    })
                });
                (id, symbol.expect("a group has a step"))
            })
            .collect()
    }

    /// The symbol of a class or module page, merged into `prev`, the symbol already under its id:
    /// supertypes and annotations are added once, and the docs, flags and file are kept.
    fn namespace(&self, ns: &Namespace, prev: Option<Symbol>) -> Symbol {
        let id = ns.id();
        let kind = if ns.kind() == "module" {
            Kind::Mixin
        } else {
            Kind::Class
        };
        let doc = ns.doc();
        let prev =
            prev.unwrap_or_else(|| Symbol::new(id, kind, id.rsplit("::").next().unwrap_or(id)));
        let parents = ns
            .superclass()
            .filter(|sc| !sc.is_empty() && *sc != "Object")
            .map(|sc| ("extends", sc))
            .into_iter()
            .chain(ns.mixins("Includes:").into_iter().map(|m| ("includes", m)))
            .chain(ns.mixins("Extends:").into_iter().map(|m| ("extends", m)));
        let supertypes = parents.fold(prev.supertypes.clone(), |list, (relation, name)| {
            Self::with_supertype(list, relation, self.types.parse(name, id))
        });
        let annotations: Vec<String> = prev
            .annotations
            .iter()
            .cloned()
            .chain(doc.annotations())
            .collect();
        let ext = Ext::new()
            .opt_value("examples", doc.examples())
            .text("kind", ns.kind())
            .text_opt("superclass", ns.superclass())
            .opt_value("tags", doc.tags_json())
            .text_opt("file", ns.file().filter(|_| !prev.ext.contains_key("file")));
        let (location, derived) = ns.location();
        let ext = ext.flag(Self::DERIVED, prev.location.is_none() && derived);
        let prev = ext.apply(prev);
        Symbol {
            location: prev.location.clone().or(Some(location)),
            kind,
            visibility: Visibility::Public,
            docs: prev.docs.or_else(|| doc.clean()),
            internal: prev.internal || doc.internal(),
            deprecated: prev.deprecated.or_else(|| doc.deprecation(false)),
            annotations: annotations
                .iter()
                .enumerate()
                .filter(|(at, a)| !annotations[..*at].contains(a))
                .map(|(_, a)| a.clone())
                .collect(),
            supertypes,
            ..prev
        }
    }

    /// The supertypes with one more added, unless one of the same relation already names the same
    /// target, or the same text when there is no target.
    fn with_supertype(list: Vec<Supertype>, relation: &str, ty: TypeRef) -> Vec<Supertype> {
        let key = |t: &TypeRef| {
            t.target
                .clone()
                .unwrap_or_else(|| Types::unrooted(&t.text).to_string())
        };
        if list
            .iter()
            .any(|s| s.relation == relation && key(&s.ty) == key(&ty))
        {
            list
        } else {
            list.into_iter()
                .chain(once(Supertype {
                    relation: relation.into(),
                    ty,
                }))
                .collect()
        }
    }

    /// The symbol of a constant of `ns`: public, with its value and docs.
    fn constant(ns: &Namespace, c: Constant<'_>) -> Symbol {
        let doc = Doc::plain(c.docs);
        let symbol = Symbol {
            visibility: Visibility::Public,
            value: c.value.map(String::from),
            docs: doc.clean(),
            internal: doc.internal(),
            ..Symbol::new(format!("{}::{}", ns.id(), c.name), Kind::Constant, c.name)
        };
        Ext::new().text("visibility", "public").apply(symbol)
    }

    /// The method blocks of every namespace, or the attribute blocks, in page order.
    fn blocks(&self, attributes: bool) -> Vec<Block<'a>> {
        self.namespaces
            .iter()
            .flat_map(|ns| ns.blocks())
            .filter(|block| block.is_attribute() == attributes)
            .collect()
    }

    /// The method symbols by id. A later block listed under an id replaces an earlier one.
    fn methods(&self) -> BTreeMap<String, Symbol> {
        self.blocks(false)
            .into_iter()
            .flat_map(|block| {
                let names = block.aliases().iter().map(String::as_str);
                names
                    .chain(once(block.name()))
                    .map(move |name| (block.id(name), self.method(block, name)))
            })
            .collect()
    }

    /// The method or constructor symbol `block` gives under `name`: its signature from the
    /// heading and the tags, its visibility, docs and ext entries.
    fn method(&self, block: Block<'_>, name: &str) -> Symbol {
        let ctor = name == "initialize" && !block.is_class();
        let doc = block.doc();
        let symbol = Symbol {
            parent: Some(block.owner().to_string()),
            modifiers: Self::modifiers(&[(block.is_class(), "static")]),
            visibility: Self::visibility(block.visibility()),
            signature: Some(self.signature(block, &doc, ctor)),
            docs: doc.clean(),
            internal: doc.internal(),
            deprecated: doc.deprecation(block.listed_deprecated()),
            annotations: doc.annotations(),
            location: block.location(),
            ..Symbol::new(
                block.id(name),
                if ctor {
                    Kind::Constructor
                } else {
                    Kind::Method
                },
                name,
            )
        };
        Self::block_ext(Ext::new(), block, block.path(block.name()), false)
            .opt_value("examples", doc.examples())
            .apply(symbol)
    }

    /// The signature of a method block: its heading's parameters typed by their `@param` tags,
    /// its `@return` type unless it is a constructor, and its `@raise` types.
    fn signature(&self, block: Block<'_>, doc: &Doc<'_>, ctor: bool) -> Signature {
        let owner = block.owner();
        let parse = |types: &[String]| self.types.parse(&Types::rbs(types), owner);
        let typed = |kind: &str, name: Option<&str>| doc.types(kind, name).map(|t| parse(&t));
        let heading = block.params();
        let params: Vec<Param> = if heading.is_empty() {
            // A page whose heading shows no list (a method only its RBS signature or its
            // @param tags type) gives the parameters those list, an unnamed one named by position.
            doc.rbs_params()
                .into_iter()
                .enumerate()
                .map(|(at, p)| Param {
                    name: p.name.unwrap_or_else(|| format!("arg{}", at + 1)),
                    kind: ParamKind::Positional,
                    ty: Some(parse(std::slice::from_ref(&p.ty))),
                    optional: false,
                    default: None,
                })
                .collect()
        } else {
            heading
                .into_iter()
                .enumerate()
                .map(|(at, p)| {
                    let kind = p.kind();
                    Param {
                        name: p.name().to_string(),
                        kind,
                        ty: doc
                            .param_types(at, p.name())
                            .filter(|_| kind != ParamKind::Block)
                            .map(|types| parse(&types)),
                        optional: p.default.is_some()
                            || matches!(
                                kind,
                                ParamKind::Variadic | ParamKind::KeywordVariadic | ParamKind::Block
                            ),
                        default: p.default,
                    }
                })
                .collect()
        };
        Signature {
            params,
            returns: typed("return", None).filter(|_| !ctor),
            throws: doc
                .raises()
                .into_iter()
                .map(|t| parse(std::slice::from_ref(t)))
                .collect(),
        }
    }

    /// The ext entries of a method or accessor at `path` merged into `ext`: its scope,
    /// visibility, path, file and line, its parameters and its tags.
    fn block_ext(ext: Ext, block: Block<'_>, path: String, accessor: bool) -> Ext {
        let params: Vec<Value> = block.params().iter().map(|p| p.json()).collect();
        let entries = [
            ("scope", Some(Value::from(block.scope()))),
            ("visibility", block.visibility().map(Value::from)),
            ("path", Some(Value::from(path))),
            ("file", block.file().map(Value::from)),
            ("line", block.line().map(Value::from)),
            ("explicit", Some(Value::Bool(true))),
            ("attr", accessor.then_some(Value::Bool(true))),
            (
                "params",
                (!accessor && !params.is_empty()).then_some(Value::Array(params)),
            ),
            ("tags", block.doc().tags_json()),
        ];
        entries
            .into_iter()
            .fold(ext, |ext, (key, value)| match value {
                Some(value) => ext.merge(key, value),
                None => ext,
            })
    }

    /// The property symbols by id, each folded from the attribute blocks listed under it.
    fn attributes(&self) -> BTreeMap<String, Symbol> {
        let blocks = self
            .blocks(true)
            .into_iter()
            .map(|block| (block.id(block.base()), block));
        Self::grouped(blocks)
            .into_iter()
            .map(|(id, blocks)| (id.clone(), self.attribute(&id, &blocks)))
            .collect()
    }

    /// The property `id` from its blocks: the first reader and the first writer give its type,
    /// docs and flags, and every accessor adds its ext entries.
    fn attribute(&self, id: &str, blocks: &[Block<'_>]) -> Symbol {
        let last = blocks[blocks.len() - 1];
        let accessors: Vec<(Block<'_>, String)> =
            blocks.iter().flat_map(Block::accessors).collect();
        let first = |writes: bool| accessors.iter().find(|(_, n)| n.ends_with('=') == writes);
        let (reader, writer) = (first(false).map(|a| a.0), first(true).map(|a| a.0));
        let both = || reader.into_iter().chain(writer);
        let ty = reader
            .and_then(|b| b.doc().types("return", None))
            .or_else(|| {
                writer.and_then(|b| {
                    b.doc()
                        .types("param", None)
                        .or_else(|| b.doc().types("return", None))
                })
            });
        let symbol = Symbol {
            parent: Some(last.owner().to_string()),
            modifiers: Self::modifiers(&[
                (last.is_class(), "static"),
                (reader.is_some() && writer.is_none(), "readonly"),
                (writer.is_some() && reader.is_none(), "writeonly"),
            ]),
            visibility: Self::visibility(
                accessors
                    .iter()
                    .find_map(|(b, _)| b.visibility())
                    .or(Some("public")),
            ),
            ty: ty.map(|t| self.types.parse(&Types::rbs(&t), last.owner())),
            docs: both().find_map(|b| b.doc().clean()),
            internal: both().any(|b| b.doc().internal()),
            deprecated: both().find_map(|b| b.doc().deprecation(b.listed_deprecated())),
            location: both().find_map(|b| b.location()),
            ..Symbol::new(id, Kind::Property, last.base())
        };
        let ext = Ext::new()
            .text("scope", last.scope())
            .flag("read", reader.is_some())
            .flag("write", writer.is_some());
        accessors
            .into_iter()
            .fold(ext, |ext, (block, name)| {
                Self::block_ext(ext, block, block.path(&name), true)
            })
            .apply(symbol)
    }

    /// The aliases method blocks list, each as its namespace, the alias and the method it names.
    fn aliases(&self) -> Vec<(&'a str, &'a str, &'a str)> {
        self.blocks(false)
            .into_iter()
            .flat_map(|block| {
                let aliases = block.aliases().iter();
                aliases.map(move |alias| (block.owner(), alias.as_str(), block.name()))
            })
            .collect()
    }

    /// Adds one alias, always written with `#`. When a method is listed under the alias's id, that
    /// symbol gets the `alias_of` entry; otherwise the alias copies the method it names, or is a
    /// bare method noted as unresolved when that method is missing.
    fn alias(
        (symbols, notes): (BTreeMap<String, Symbol>, Vec<Unresolved>),
        defined: &BTreeSet<String>,
        (owner, alias, method): (&str, &str, &str),
    ) -> (BTreeMap<String, Symbol>, Vec<Unresolved>) {
        let id = format!("{owner}#{alias}");
        let existing = symbols.get(&id).filter(|_| defined.contains(&id));
        let (symbol, note) = match (existing, symbols.get(&format!("{owner}#{method}"))) {
            (Some(existing), _) => (existing.clone(), None),
            (None, Some(target)) => (
                Symbol {
                    id: id.clone(),
                    name: alias.to_string(),
                    ..target.clone()
                },
                None,
            ),
            (None, None) => (
                Symbol {
                    parent: Some(owner.to_string()),
                    visibility: Visibility::Public,
                    ..Symbol::new(&id, Kind::Method, alias)
                },
                Some(Unresolved {
                    symbol: Some(id.clone()),
                    reason: format!("alias target {method} not found"),
                }),
            ),
        };
        let symbol = Ext::new().text("alias_of", method).apply(symbol);
        (
            symbols.into_iter().chain(once((id, symbol))).collect(),
            notes.into_iter().chain(note).collect(),
        )
    }

    /// The symbols with each one that has no parent given its closest enclosing namespace, and
    /// each one internal when it or an ancestor is. Only namespaces and constants lack a parent.
    fn settled(symbols: BTreeMap<String, Symbol>) -> BTreeMap<String, Symbol> {
        let namespaces: BTreeSet<&str> = symbols
            .values()
            .filter(|s| matches!(s.kind, Kind::Class | Kind::Mixin))
            .map(|s| s.id.as_str())
            .collect();
        let parents: BTreeMap<String, Option<String>> = symbols
            .iter()
            .map(|(id, s)| {
                let enclosing =
                    successors(s.id.rsplit_once("::"), |(outer, _)| outer.rsplit_once("::"))
                        .map(|(outer, _)| outer)
                        .find(|outer| namespaces.contains(outer));
                let parent = s.parent.clone().or_else(|| enclosing.map(String::from));
                (id.clone(), parent)
            })
            .collect();
        let internal: BTreeSet<&str> = symbols
            .values()
            .filter(|s| s.internal)
            .map(|s| s.id.as_str())
            .collect();
        let inherited: BTreeSet<String> = parents
            .iter()
            .filter(|(_, parent)| {
                successors(Option::clone(parent), |p| parents.get(p).cloned().flatten())
                    .any(|p| internal.contains(p.as_str()))
            })
            .map(|(id, _)| id.clone())
            .collect();
        symbols
            .into_iter()
            .map(|(id, s)| {
                let symbol = Symbol {
                    internal: s.internal || inherited.contains(&id),
                    parent: parents.get(&id).cloned().flatten(),
                    ..s
                };
                (id, symbol)
            })
            .collect()
    }

    /// The symbols with each one that has no location given the file of its nearest ancestor that
    /// has one, with no line, and marked derived when that ancestor's file is. A constant, an
    /// unresolved alias or a block without a source table has no location of its own.
    fn located(symbols: BTreeMap<String, Symbol>) -> BTreeMap<String, Symbol> {
        let inherited: BTreeMap<String, (Location, bool)> = symbols
            .values()
            .filter(|s| s.location.is_none())
            .filter_map(|s| {
                let ancestors = successors(s.parent.as_ref(), |p| {
                    symbols.get(*p).and_then(|parent| parent.parent.as_ref())
                });
                let owner = ancestors
                    .filter_map(|p| symbols.get(p))
                    .find(|parent| parent.location.is_some())?;
                let location = Location {
                    line: None,
                    ..owner.location.clone()?
                };
                let derived = owner.ext.get(Self::DERIVED) == Some(&Value::Bool(true));
                Some((s.id.clone(), (location, derived)))
            })
            .collect();
        symbols
            .into_iter()
            .map(|(id, s)| match inherited.get(&id) {
                Some((location, derived)) => {
                    let symbol = Symbol {
                        location: Some(location.clone()),
                        ..s
                    };
                    (id, Ext::new().flag(Self::DERIVED, *derived).apply(symbol))
                }
                None => (id, s),
            })
            .collect()
    }

    /// The symbol with the `html_lacks` entry its kind needs: what the generator's HTML leaves out.
    /// YARD's HTML shows no RBS, while RDoc's shows the first overload of each method and
    /// attribute.
    fn lacking(symbol: Symbol, generator: Generator) -> Symbol {
        let lacks: &[&str] = match (symbol.kind, generator) {
            (Kind::Class | Kind::Mixin, _) => &["line", "rbs_declaration"],
            (Kind::Constant, _) => &["rbs_type"],
            (Kind::Method | Kind::Constructor, Generator::Yard) => {
                &["rbs_signature", "rbs_overloads"]
            }
            (Kind::Method | Kind::Constructor, Generator::Rdoc) => &["rbs_overloads"],
            (Kind::Property, Generator::Yard) => &["rbs_signature", "rbs_overloads"],
            _ => return symbol,
        };
        if lacks.is_empty() {
            return symbol;
        }
        Ext::new()
            .texts("html_lacks", lacks.iter().map(|l| l.to_string()).collect())
            .apply(symbol)
    }

    /// The modifiers whose condition holds, in order.
    fn modifiers(conditions: &[(bool, &str)]) -> Vec<String> {
        conditions
            .iter()
            .filter(|(on, _)| *on)
            .map(|(_, word)| word.to_string())
            .collect()
    }

    /// The model visibility a YARD word names; unknown without one.
    pub(crate) fn visibility(word: Option<&str>) -> Visibility {
        match word {
            Some("public") => Visibility::Public,
            Some("protected") => Visibility::Protected,
            Some("private") => Visibility::Private,
            _ => Visibility::Unknown,
        }
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "convert.test.rs"]
mod tests;
