//! Builds the Swift snapshot from the pages. The first page of each key is kept, and each symbol
//! page gives one symbol under its dotted path: its kind, modifiers (the attributes a caller sees included) and generic parameters from
//! its declaration, a callable's signature, a property's type, its parent page, its requirement
//! badge, its supertypes and its location, which a member without a source link takes from its
//! container's file. The relationships a page starts are kept as symbol-graph records,
//! and the first symbol carries the graph headers and what the pages cannot say.

use super::decl::Callable;
use super::model::DocPage;
use super::parser::Generator;
use super::types::Types;
use crate::base::convert::{Ext, SnapshotBuilder};
use crate::base::html::collapse_whitespace;
use crate::model::{
    Deprecation, Kind, Location, Origin, Signature, Snapshot, SourceInfo, Supertype, Symbol,
    TypeRef, Visibility,
};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::iter::{once, successors};

/// One conversion: the pages kept, the links between them, and the modules they document.
pub(crate) struct Conversion<'a> {
    /// The first page of each key, modules included, in key order.
    pages: BTreeMap<String, &'a DocPage>,
    /// The key of the first page of each canonical URL.
    urls: BTreeMap<&'a str, String>,
    /// The modules of every module page and of every symbol page kept, in name order.
    modules: BTreeSet<String>,
    /// The keys of the protocol requirements that a second page documents under the same name: the
    /// default implementation that a protocol extension gives them.
    defaulted: BTreeSet<String>,
    /// The overloads of each key that holds callables with different parameter types: the page of
    /// each, under the parameter types it writes. A key listed here has no entry of its own in
    /// `symbols`; each overload is its own symbol, so a pair of snapshots can match them by type.
    overloads: BTreeMap<String, BTreeMap<String, &'a DocPage>>,
    /// The generator that read the pages.
    generator: Generator,
}

/// The kinds of a callable that Swift lets a module overload by its parameter types.
const OVERLOADABLE: [&str; 6] = [
    "swift.func",
    "swift.method",
    "swift.type.method",
    "swift.init",
    "swift.subscript",
    "swift.type.subscript",
];

/// The text between an id and the parameter types that tell its overload from the others, as in
/// `Lib.f(_:)#Int`. A name written by DocC never has it.
pub(crate) const OVERLOAD_MARK: char = '#';

impl<'a> Conversion<'a> {
    /// The conversion of the pages read from the input, in input order.
    pub(crate) fn new(pages: &'a [DocPage], generator: Generator) -> Self {
        // Overloads share one key; the first page wins, except that a page naming a source line
        // is kept over a twin that names none, so an operator still points at its declaration.
        let lined = |p: &DocPage| p.location().is_some_and(|l| l.line.is_some());
        let mut kept: BTreeMap<String, &DocPage> = BTreeMap::new();
        for page in pages {
            match kept.get(&page.key()) {
                Some(first) if lined(first) || !lined(page) => {}
                _ => {
                    kept.insert(page.key(), page);
                }
            }
        }
        let symbols = kept.values().filter(|p| !p.is_module());
        let modules = pages
            .iter()
            .filter(|p| p.is_module())
            .chain(symbols.copied());
        let mut by_key: BTreeMap<String, (BTreeSet<&str>, bool)> = BTreeMap::new();
        for page in pages.iter().filter(|p| !p.is_module()) {
            let (urls, required) = by_key.entry(page.key()).or_default();
            urls.insert(page.url());
            *required |= page.requirement() == Some("requirementOf");
        }
        let defaulted: BTreeSet<String> = by_key
            .into_iter()
            .filter(|(_, (urls, required))| *required && urls.len() > 1)
            .map(|(key, _)| key)
            .collect();
        let mut conversion = Self {
            overloads: BTreeMap::new(),
            defaulted,
            urls: pages.iter().rev().map(|p| (p.url(), p.key())).collect(),
            modules: modules.map(|p| p.module().to_string()).collect(),
            pages: kept,
            generator,
        };
        conversion.overloads = conversion.overloads_of(pages);
        conversion
    }

    /// The overloads of every key whose pages write callables with different parameter types.
    /// Pages that write the same types are one overload, of which the one naming a source line
    /// wins, then the first. A protocol requirement that a second page gives a default, an
    /// operator and a member the type only inherits are never split.
    fn overloads_of(
        &self,
        pages: &'a [DocPage],
    ) -> BTreeMap<String, BTreeMap<String, &'a DocPage>> {
        let lined = |p: &DocPage| p.location().is_some_and(|l| l.line.is_some());
        let mut groups: BTreeMap<String, BTreeMap<String, &'a DocPage>> = BTreeMap::new();
        let mut excluded: BTreeSet<String> = BTreeSet::new();
        for page in pages.iter().filter(|p| !p.is_module()) {
            let key = page.key();
            if !OVERLOADABLE.contains(&page.kind())
                || page.synthesized()
                || self.defaulted.contains(&key)
            {
                excluded.insert(key);
                continue;
            }
            let signature = self.signature(page);
            let group = groups.entry(key).or_default();
            match group.get(&signature) {
                Some(first) if lined(first) || !lined(page) => {}
                _ => {
                    group.insert(signature, page);
                }
            }
        }
        groups
            .into_iter()
            .filter(|(key, group)| group.len() > 1 && !excluded.contains(key))
            .collect()
    }

    /// The parameter types a page's callable writes, comma-separated.
    fn signature(&self, page: &DocPage) -> String {
        let callable = page.decl().callable(&self.types(page));
        let params = callable.iter().flat_map(|c| c.params.iter());
        let types: Vec<String> = params
            .map(|p| p.ty.as_ref().map_or(String::new(), |t| t.text.clone()))
            .collect();
        types.join(",")
    }

    /// The snapshot of the pages, the first symbol carrying the graph headers and `gaps`.
    pub(crate) fn snapshot(&self, gaps: &[&str]) -> Snapshot {
        let single = self
            .pages
            .iter()
            .filter(|(key, p)| !p.is_module() && !self.overloads.contains_key(*key))
            .map(|(_, p)| (p.id(), self.symbol(p)));
        let overloaded = self.overloads.values().flat_map(|group| {
            group.iter().map(|(signature, p)| {
                let id = format!("{}{OVERLOAD_MARK}{signature}", p.id());
                let symbol = self.symbol(p);
                (id.clone(), Symbol { id, ..symbol })
            })
        });
        let symbols: BTreeMap<String, Symbol> = single.chain(overloaded).collect();
        let tool = self.generator.tool();
        let graphs = self.modules.iter().map(|module| {
            let version = json!({"major": 0, "minor": 6, "patch": 0});
            json!({
                "metadata": {"formatVersion": version, "generator": tool},
                "module": {"name": module, "platform": {}},
            })
        });
        let first = Ext::new()
            .value("swift_graphs", Value::Array(graphs.collect()))
            .texts("html_gaps", gaps.iter().map(|g| g.to_string()).collect());
        let symbols = symbols.into_values().enumerate();
        let package = self.modules.first().map_or("", String::as_str);
        SnapshotBuilder::new("swift", package)
            .source(SourceInfo {
                tool: self.generator.tool().into(),
                tool_version: None,
                format_version: None,
            })
            .symbols(symbols.map(|(at, s)| if at == 0 { first.clone().apply(s) } else { s }))
            .build()
    }

    /// The symbol page under a key.
    fn page(&self, key: &str) -> Option<&'a DocPage> {
        self.pages.get(key).copied().filter(|p| !p.is_module())
    }

    /// The symbol page of a page's container, when the input has one.
    fn parent(&self, page: &DocPage) -> Option<&'a DocPage> {
        let parts = page.components();
        (parts.len() > 2)
            .then(|| self.page(&parts[..parts.len() - 1].join("/")))
            .flatten()
    }

    /// The type reader of a page's declaration: its own generic parameters are in reach, then
    /// those of each enclosing page, nearest first.
    fn types(&self, page: &DocPage) -> Types {
        let enclosing = successors(Some(page), |p| self.parent(p)).map(DocPage::decl);
        let names: Vec<String> = enclosing
            .flat_map(|decl| decl.generic_names().into_iter().map(String::from))
            .collect();
        Types::new(&names.iter().map(String::as_str).collect::<Vec<_>>())
    }

    /// Where a page's symbol is: its own source link, else the file of its nearest enclosing page
    /// that has one, with no line.
    fn location(&self, page: &DocPage) -> Option<Location> {
        let inherited = successors(self.parent(page), |p| self.parent(p)).find_map(|p| {
            let location = p.location()?;
            Some(Location {
                line: None,
                ..location
            })
        });
        page.location().or(inherited)
    }

    /// `required` or `optional` for a protocol member whose badge says so, under its parent.
    fn requirement(&self, page: &DocPage) -> Option<&'static str> {
        let kind = self.parent(page).and(page.requirement())?;
        Some(if kind == "requirementOf" {
            "required"
        } else {
            "optional"
        })
    }

    /// The symbol of one page, with every fact its declaration and its page give.
    fn symbol(&self, page: &DocPage) -> Symbol {
        let (decl, kind, types) = (page.decl(), page.kind(), self.types(page));
        let callable = decl.callable(&types);
        let requirement = self.requirement(page);
        let modifiers: Vec<String> = (decl.modifiers().into_iter())
            .chain(callable.iter().flat_map(Callable::modifiers))
            .chain(decl.leading_attributes())
            .collect();
        let modifiers = (modifiers.iter().enumerate())
            .filter(|(at, m)| !modifiers[..*at].contains(m))
            .map(|(_, m)| m.clone())
            .chain((requirement == Some("optional")).then(|| "optional".into()));
        let last = page.path().last().map_or("", String::as_str);
        let name = last.split('(').next().unwrap_or(last);
        let ty = match kind {
            "swift.property" | "swift.type.property" | "swift.var" => decl.property_type(),
            "swift.typealias" => decl.alias_type().map(String::from),
            _ => None,
        };
        let signature = callable
            .as_ref()
            .filter(|c| kind != "swift.enum.case" || !c.params.is_empty());
        let symbol = Symbol {
            parent: self.parent(page).map(DocPage::id),
            visibility: Visibility::Public,
            modifiers: modifiers.collect(),
            type_params: decl.type_params(&types),
            supertypes: self.supertypes(page),
            signature: signature.map(|c| Signature {
                params: c.params.clone(),
                returns: c.returns.clone(),
                throws: c.throws.clone(),
            }),
            ty: ty.map(|t| types.parse(&t)),
            value: (kind == "swift.enum.case")
                .then(|| decl.raw_value())
                .flatten(),
            deprecated: page.deprecated().then_some(Deprecation {
                message: None,
                since: None,
                for_removal: false,
            }),
            internal: name.starts_with('_'),
            docs: page.docs(),
            annotations: decl.annotations(),
            location: self.location(page),
            ..Symbol::new(page.id(), Self::kind(page, decl.introducer()), name)
        };
        self.ext(page, callable.as_ref(), requirement).apply(symbol)
    }

    /// The ext entries of a page's symbol: a callable's labels, failable mark and thrown type, a
    /// property's lack of a setter, the constraints,
    /// `where` clause and availability, the symbol and relationship records, the page key, the
    /// kind and declaration as written, and the container of a member whose parent is missing.
    fn ext(&self, page: &DocPage, callable: Option<&Callable>, requirement: Option<&str>) -> Ext {
        let (decl, kind) = (page.decl(), page.kind());
        let has_params = callable.is_some_and(|c| !c.params.is_empty());
        let labelled = !matches!(kind, "swift.enum.case" | "swift.macro") || has_params;
        let labels = callable
            .filter(|_| labelled)
            .map(|c| c.labels.iter().map(|l| json!(l)).collect());
        let failable = callable
            .and(decl.failable())
            .filter(|_| kind == "swift.init");
        let bounds = decl.associated_bounds();
        let is_property = matches!(kind, "swift.property" | "swift.type.property" | "swift.var");
        let id = page.id();
        let container = (self.parent(page).is_none() && page.path().len() > 1)
            .then(|| id.rsplit_once('.').map_or("", |(c, _)| c));
        let lists = [
            ("constraints", decl.other_constraints()),
            ("availability", page.availability()),
            ("swift_relationships", self.records(page)),
        ];
        let ext = lists.into_iter().fold(Ext::new(), |ext, (key, list)| {
            ext.when(!list.is_empty(), key, Value::Array(list))
        });
        ext.opt_value("param_labels", labels.map(Value::Array))
            .text_opt("failable", failable.map(String::from))
            .text_opt("throws", callable.and_then(Callable::thrown_type))
            .text_opt("where", decl.where_clause())
            .value("swift_symbol", page.record())
            .text("html_key", page.key())
            .text("swift_kind", kind)
            .text("access_level", "public")
            .text("declaration", collapse_whitespace(decl.text()))
            .text_opt("container", container)
            .text_opt("protocol_requirement", requirement)
            .text_opt(
                "conformance_constraints",
                page.constraints().map(String::from),
            )
            .flag("get_only", is_property && decl.is_get_only())
            .flag("class_bound", decl.is_class_bound())
            .flag(
                "discardable_result",
                decl.annotations().iter().any(|a| a == "@discardableResult"),
            )
            .flag("synthesized", page.synthesized())
            .flag(
                "extension_only",
                requirement.is_none()
                    && kind != "swift.associatedtype"
                    && self
                        .parent(page)
                        .is_some_and(|parent| parent.kind() == "swift.protocol"),
            )
            .flag(
                "has_default",
                self.defaulted.contains(&page.key()) || decl.has_associated_default(),
            )
            .when(
                kind == "swift.associatedtype" && !bounds.is_empty(),
                "bounds",
                json!(bounds),
            )
    }

    /// The model kind of a page. A function outside any type is a function and a method inside
    /// one, and a variable introduced with `let` is a constant.
    fn kind(page: &DocPage, introducer: Option<&str>) -> Kind {
        let nested = page.path().len() > 1;
        match page.kind() {
            "swift.struct" => Kind::Struct,
            "swift.class" => Kind::Class,
            "swift.enum" => Kind::Enum,
            "swift.protocol" => Kind::Protocol,
            "swift.typealias" | "swift.associatedtype" => Kind::TypeAlias,
            "swift.enum.case" => Kind::EnumCase,
            "swift.init" => Kind::Constructor,
            "swift.func" | "swift.func.op" if !nested => Kind::Function,
            "swift.property" | "swift.type.property" => Kind::Property,
            "swift.var" if introducer == Some("let") => Kind::Constant,
            "swift.var" => Kind::Variable,
            "swift.macro" => Kind::Macro,
            _ => Kind::Method,
        }
    }

    /// The `Conforms To` and `Inherits From` entries of a page, sorted by relation and text with
    /// the first of each pair kept. An entry that links to a symbol page is internal and targets
    /// it; any other is the standard library's when it says `Swift.`, and external otherwise.
    fn supertypes(&self, page: &DocPage) -> Vec<Supertype> {
        let entries = page
            .supertypes()
            .into_iter()
            .rev()
            .map(|(relation, link, text)| {
                let key = link.and_then(|link| self.urls.get(link.as_str()));
                let ty = match key.map(|key| (key, self.page(key))) {
                    Some((_, Some(target))) => TypeRef {
                        origin: Origin::Internal,
                        target: Some(target.id()),
                        ..TypeRef::text(target.path().join("."))
                    },
                    unresolved => {
                        let text = unresolved.map_or(text.to_string(), |(key, _)| {
                            format!("{}:{key}", self.generator.scheme())
                        });
                        let builtin = text.starts_with("Swift.");
                        TypeRef {
                            origin: if builtin {
                                Origin::Builtin
                            } else {
                                Origin::External
                            },
                            ..TypeRef::text(text)
                        }
                    }
                };
                let relation = if relation == "conformsTo" {
                    "conforms"
                } else {
                    "extends"
                };
                (
                    (relation, ty.text.clone()),
                    Supertype {
                        relation: relation.into(),
                        ty,
                    },
                )
            });
        entries.collect::<BTreeMap<_, _>>().into_values().collect()
    }

    /// The relationships a page starts, each once, as symbol-graph records: its membership in its
    /// parent and the requirement its badge names, then its supertypes. A supertype that links to
    /// a page targets that page, and any other keeps its text as the fallback.
    fn records(&self, page: &DocPage) -> Vec<Value> {
        let record = |kind: &str, target: &str, fallback: Option<&str>| {
            let scheme = self.generator.scheme();
            let source = format!("{scheme}:{}", page.key());
            let target = format!("{scheme}:{target}");
            match fallback {
                Some(text) => json!({"kind": kind, "source": source, "target": target,
                    "targetFallback": text}),
                None => json!({"kind": kind, "source": source, "target": target}),
            }
        };
        let membership = self.parent(page).into_iter().flat_map(|parent| {
            let key = parent.key();
            once("memberOf")
                .chain(page.requirement())
                .map(|kind| record(kind, &key, None))
                .collect::<Vec<_>>()
        });
        let supers = page.supertypes().into_iter().map(|(relation, link, text)| {
            match link.and_then(|link| self.urls.get(link.as_str())) {
                Some(key) => record(relation, key, None),
                None => record(relation, text, Some(text)),
            }
        });
        let all: Vec<Value> = membership.chain(supers).collect();
        all.iter()
            .enumerate()
            .filter(|(at, r)| !all[..*at].contains(r))
            .map(|(_, r)| r.clone())
            .collect()
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "convert.test.rs"]
mod tests;
