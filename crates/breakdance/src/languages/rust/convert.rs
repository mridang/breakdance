//! Builds the Rust snapshot from the pages of one crate. A module page gives its module and the
//! other crates' items it re-exports; an item page gives its item, then its fields, variants or
//! trait items, then the items of its inherent impls, with its trait impls as supertypes. A
//! re-export of the crate's own item lists its path on the first symbol of that id, and symbols
//! that still share an id are told apart by their kind.

use super::attribute::Attribute;
use super::decl::{Callable, Generic, Text};
use super::parsers::rustdoc::page::{Element, RustPage};
use super::parsers::rustdoc::source_page::SourcePage;
use super::types::Types;
use crate::base::convert::{Ext, SnapshotBuilder};
use crate::base::html::collapse_whitespace;
use crate::model::{
    Kind, Location, Param, ParamKind, Signature, Snapshot, SourceInfo, Supertype, Symbol,
    TypeParam, TypeRef, Unresolved, Visibility,
};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use std::iter::once;

/// A symbol a page gives, or a note on what it could not read.
type Read = Result<Symbol, Unresolved>;

/// One conversion: the pages of the crate, read.
pub(crate) struct Conversion<'a> {
    /// The rustdoc pages, in input order.
    pages: &'a [RustPage],
    /// The source pages, which are the only pages that show `#[must_use]`.
    sources: &'a [SourcePage],
}

impl<'a> Conversion<'a> {
    /// What the rendered HTML cannot give, listed on the crate root.
    const HTML_GAPS: &'static [&'static str] = &[
        "doc(hidden) items are not rendered",
        "derives appear as plain trait implementations with no derive marker",
        "trait implementations of a local trait for foreign types are only in the trait's \
         JavaScript data",
        "cfg features appear only as the rendered portability note (ext portability)",
        "`pub use x as _` re-exports are not rendered",
    ];

    /// The conversion of the pages.
    pub(crate) fn new(pages: &'a [RustPage], sources: &'a [SourcePage]) -> Self {
        Self { pages, sources }
    }

    /// The snapshot of the crate whose root page is `root`. Each re-export of the crate's own item
    /// is listed on the first symbol of its target's id, or noted when no page documents it.
    pub(crate) fn snapshot(&self, root: &RustPage) -> Snapshot {
        let read = self.pages.iter().flat_map(|page| {
            let read = Self::page(page).into_iter();
            read.map(move |item| item.map(|symbol| Self::placed(symbol, page)))
        });
        let (symbols, gaps): (Vec<Read>, Vec<Read>) = read.partition(Result::is_ok);
        let symbols: Vec<Symbol> = symbols
            .into_iter()
            .flatten()
            .map(|s| self.marked(s))
            .collect();
        let ids = symbols.iter().enumerate().rev();
        let first: BTreeMap<&str, usize> = ids.map(|(at, s)| (s.id.as_str(), at)).collect();
        let (found, missing): (Vec<_>, Vec<_>) = self
            .links()
            .into_iter()
            .partition(|(target, _)| first.contains_key(target.as_str()));
        let notes = missing.into_iter().map(|(target, export)| {
            let reason = format!("re-export of `{target}`, which has no documented page");
            Self::gap(&export, &reason)
        });
        let exports: Vec<(usize, String)> = found
            .into_iter()
            .filter(|(target, export)| export != target)
            .map(|(target, export)| (first[target.as_str()], export))
            .collect();
        let symbols = symbols.into_iter().enumerate().map(|(at, s)| {
            let names = exports.iter().filter(|(i, _)| *i == at);
            Self::listed(Ext::new(), "reexported_as", names.map(|e| e.1.clone())).apply(s)
        });
        let source = SourceInfo {
            tool: "rustdoc-html".into(),
            tool_version: root.version(),
            format_version: None,
        };
        let kind = |s: &Symbol| format!("{:?}", s.kind).to_lowercase();
        SnapshotBuilder::new("rust", &root.module)
            .source(source)
            .symbols(symbols.collect::<Vec<_>>())
            .notes(notes.chain(gaps.into_iter().filter_map(Result::err)))
            .suffix_duplicates(|s, _| format!("{}#{}", s.id, kind(s)))
            .build()
    }

    /// The symbol, marked with the crate its location is in when its page re-exports another
    /// crate's module, so the location is matched against that crate's folder.
    fn placed(symbol: Symbol, page: &RustPage) -> Symbol {
        match page.declared_in() {
            Some(krate) if symbol.location.is_some() => {
                Ext::new().text("location_crate", krate).apply(symbol)
            }
            _ => symbol,
        }
    }

    /// The crate's own items the module pages re-export: each target, with its exported path.
    fn links(&self) -> Vec<(String, String)> {
        let modules = self.pages.iter().filter(|page| page.is_module());
        let links = modules.flat_map(|page| {
            let own = page.reexports().into_iter();
            let own = own.filter_map(|(name, t)| Some((t.filter(|t| page.is_own(t))?, name)));
            own.map(|(t, name)| (t.to_string(), format!("{}::{name}", page.module)))
                .collect::<Vec<_>>()
        });
        links.collect()
    }

    /// What one page gives: a module, an item, or nothing for any other rustdoc page.
    fn page(page: &RustPage) -> Vec<Read> {
        match page.item() {
            _ if page.is_module() => Self::module(page),
            Some((kind, keyword)) => Self::item(page, kind, keyword),
            None => vec![],
        }
    }

    /// A module page: the other crates' items it re-exports, then the module itself.
    fn module(page: &RustPage) -> Vec<Read> {
        let (root, module) = (page.is_root(), page.module.as_str());
        let location = page.location();
        let listed = page.reexports().into_iter();
        let reexports = listed.filter(|(_, t)| !t.is_some_and(|t| page.is_own(t)));
        let reexports = reexports.map(|(name, target)| {
            let path = format!("{module}::{name}");
            let symbol = Self::member(module, &path, Kind::Other, name);
            let symbol = Self::derived(symbol, location.as_ref());
            match target {
                Some(t) => Ok(Ext::new().text("reexport_of", t).apply(symbol)),
                None => Err(Self::gap(&path, "re-export without a link to its item")),
            }
        });
        let parent = module.rsplit_once("::").filter(|_| !root);
        let symbol = Symbol {
            parent: parent.map(|(p, _)| p.to_string()),
            visibility: Visibility::Public,
            docs: page.own("docs").map(String::from),
            location: location.clone(),
            ..Symbol::new(module, Kind::Package, &page.name)
        };
        let ext = Ext::new()
            .text("rust_kind", if root { "crate" } else { "module" })
            .text_opt("crate_version", page.own("crate_version").filter(|_| root))
            .when(root, "html_gaps", json!(Self::HTML_GAPS));
        let globs = page.glob_reexports().into_iter().map(String::from);
        let ext = Self::listed(ext, "glob_reexports", globs);
        reexports.chain(once(Ok(ext.apply(symbol)))).collect()
    }

    /// An item page: the item from its declaration, then what its kind lists under it.
    fn item(page: &RustPage, kind: Kind, keyword: &str) -> Vec<Read> {
        let types = Types::new(page.krate(), &page.links);
        let (raw, id) = (page.decl("raw"), format!("{}::{}", page.module, page.name));
        let text = collapse_whitespace(raw);
        let attributes = page.attributes();
        let exhaustive = attributes.iter().filter(|a| *a == "non_exhaustive");
        let modifiers = exhaustive.cloned().collect();
        let symbol = Symbol {
            internal: page.name.starts_with("__"),
            docs: page.own("docs").map(String::from),
            deprecated: page.badge("deprecated").map(|b| Text(b).deprecation()),
            modifiers,
            annotations: attributes,
            location: page.location(),
            ..Self::member(&page.module, &id, kind, &page.name)
        };
        let stripped = raw.contains("private fields") || raw.contains("fields omitted");
        let symbol = Ext::new()
            .text_opt("portability", page.badge("portability"))
            .flag("has_stripped_fields", stripped)
            .flag("has_stripped_variants", raw.contains("variants omitted"))
            .apply(symbol);
        let after = text
            .split_once(&format!(" {}", page.name))
            .map_or("", |x| x.1);
        match (keyword, Callable::parse(&text)) {
            ("fn", Some(c)) => vec![Ok(Self::callable(&types, symbol, &c, page.decl("where")))],
            ("fn", None) => {
                let gap = Self::gap(&id, "function signature not parsed");
                vec![Ok(symbol), Err(gap)]
            }
            ("const", _) => vec![Ok(Self::constant(&types, symbol, after))],
            ("static", _) => {
                let words = once("static")
                    .chain(text.contains("static mut").then_some("mut"))
                    .chain(text.contains("unsafe static").then_some("unsafe"));
                let symbol = Self::constant(&types, symbol, after);
                vec![Ok(Self::modified(symbol, words.map(String::from)))]
            }
            ("macro", _) => vec![Ok(symbol)],
            _ => Self::typed(page, &types, symbol, keyword, &text),
        }
    }

    /// A struct, enum, union, trait or type alias: its generics from the declaration, its kind's
    /// own details and members, then, for all but an alias, its impls.
    fn typed(page: &RustPage, types: &Types, s: Symbol, keyword: &str, text: &str) -> Vec<Read> {
        let id = s.id.clone();
        let rest = text.split_once(&format!("{keyword} {}", page.name));
        let (generics, after) = Text(rest.map_or("", |x| x.1)).generics();
        let after = after.trim_start();
        let types = types.with(&generics).with_self(&id);
        let symbol = Self::declared(&types, s, &generics, page.decl("where"));
        let (symbol, members) = match keyword {
            "struct" => {
                let shapes = [('{', "plain"), ('(', "tuple")];
                let shape = shapes
                    .into_iter()
                    .find(|(open, _)| after.starts_with(*open));
                let ext = Ext::new().text("struct_kind", shape.map_or("unit", |s| s.1));
                (ext.apply(symbol), Self::fields(page, &types, &id))
            }
            "union" => (symbol, Self::fields(page, &types, &id)),
            "enum" => (symbol, Self::variants(page, &types, &id)),
            "trait" => Self::traited(page, &types, symbol, after, text),
            _ => {
                let ty = after
                    .strip_prefix('=')
                    .map(|t| t.trim().trim_end_matches(';'));
                let ty = ty.map(|t| types.parse(t));
                return vec![Ok(Symbol { ty, ..symbol })];
            }
        };
        let (symbol, impls) = Self::impls(page, &types, symbol);
        once(Ok(symbol)).chain(members).chain(impls).collect()
    }

    /// A trait: its supertraits from the colon list and the `Self:` predicates, its `unsafe` and
    /// `auto` markers, its dyn compatibility, and its items.
    fn traited(
        page: &RustPage,
        types: &Types,
        s: Symbol,
        after: &str,
        text: &str,
    ) -> (Symbol, Vec<Read>) {
        let listed = after
            .strip_prefix(':')
            .map(|b| Text(b.split('{').next().unwrap_or("")));
        let mut selves = Text(page.decl("where")).predicates();
        for item in page.of("method") {
            for predicate in Text(item.text("where")).predicates() {
                if let Some(at) = selves.iter().position(|p| *p == predicate) {
                    selves.remove(at);
                }
            }
        }
        let bounds = selves
            .into_iter()
            .filter(|(lhs, _)| lhs == "Self")
            .flat_map(|(_, b)| b);
        let supers = listed
            .map(|l| l.split('+'))
            .unwrap_or_default()
            .into_iter()
            .chain(bounds);
        let supers = supers
            .filter(|t| !t.trim().is_empty())
            .map(|t| types.parse(t.trim()));
        let markers = [("unsafe trait", "unsafe"), ("auto trait", "auto")].into_iter();
        let markers = markers.filter(|(spelled, _)| text.contains(spelled));
        let note = page.own("dyn").unwrap_or("");
        let says = |words: [&str; 2]| words.iter().any(|w| note.contains(w));
        let dyn_compatible = Some(!says(["not dyn compatible", "not object safe"]));
        let items = page.of("method").into_iter().filter_map(|m| {
            let provided = m.text("id").starts_with("method.");
            Self::assoc(types, &s.id, &Ext::new(), m, provided)
        });
        let items = items.collect();
        let extends = Self::adding(vec![], supers).into_iter();
        let symbol = Symbol {
            supertypes: extends.map(|ty| Self::supertype("extends", ty)).collect(),
            ..Self::modified(s, markers.map(|m| m.1.to_string()))
        };
        let blanket = page.of("implementor").into_iter().filter_map(|block| {
            let (generics, rest) = Text(block.text("header")).impl_header();
            let (_, ty) = Text(rest).around(" for ")?;
            let declared = Generic::list(generics);
            declared
                .iter()
                .any(|g| g.name == ty)
                .then(|| block.text("header").to_string())
        });
        let ext = Ext::new().opt_value("dyn_compatible", dyn_compatible.map(Value::from));
        let ext = Self::listed(ext, "blanket_implementors", blanket);
        (ext.apply(symbol), items)
    }

    /// The fields of a struct or union.
    fn fields(page: &RustPage, types: &Types, path: &str) -> Vec<Read> {
        let fields = page.of("field").into_iter().map(|f| {
            let (name, code) = (f.name("structfield."), f.text("code"));
            let field = Symbol {
                ty: Some(types.parse(Text(code).colon().map_or(code, |(_, ty)| ty))),
                docs: f.docs(),
                deprecated: f.deprecation(),
                ..Self::member(path, &format!("{path}.{name}"), Kind::Field, name)
            };
            Ok(Self::held(field, page))
        });
        fields.collect()
    }

    /// The variants of an enum, each after its tuple fields, then every variant's named fields.
    fn variants(page: &RustPage, types: &Types, path: &str) -> Vec<Read> {
        let variants = page.of("variant").into_iter();
        let variants = variants.flat_map(|v| Self::variant(types, path, v));
        let named = page.of("subvariant").into_iter().flat_map(|block| {
            let variant = block.name("variant.").strip_suffix(".fields");
            let id = variant.map(|v| format!("{path}::{v}"));
            let fields = id
                .iter()
                .flat_map(|id| block.list("fields").iter().map(move |f| (id, f)));
            let fields = fields.filter_map(|(id, f)| {
                let (name, ty) = Text(f).colon()?;
                let symbol = Self::member(id, &format!("{id}.{name}"), Kind::Field, name);
                Some(Self::typed_as(symbol, types.parse(ty)))
            });
            fields.collect::<Vec<_>>()
        });
        let placed = variants.chain(named);
        placed.map(|s| Ok(Self::held(s, page))).collect()
    }

    /// One variant: its tuple fields, then itself with its value and its `_` positions.
    fn variant(types: &Types, path: &str, v: Element<'_>) -> Vec<Symbol> {
        let (name, head) = (v.name("variant."), v.text("head"));
        let id = format!("{path}::{name}");
        let tuple = head
            .find('(')
            .and_then(|open| Some((open, Text(head).matching(open)?)));
        let pieces = tuple.map(|(open, close)| Text(&head[open + 1..close]).split(','));
        let pieces = pieces.unwrap_or_default();
        let hidden: Vec<usize> = (0..pieces.len()).filter(|at| pieces[*at] == "_").collect();
        let non_exhaustive = v
            .list("attributes")
            .iter()
            .any(|a| a == "#[non_exhaustive]");
        let variant = Symbol {
            docs: v.docs(),
            value: Text(head).around(" = ").map(|(_, value)| value.to_string()),
            ..Self::modified(
                Self::member(path, &id, Kind::EnumCase, name),
                non_exhaustive.then(|| "non_exhaustive".to_string()),
            )
        };
        let variant = Ext::new()
            .flag("has_stripped_fields", !hidden.is_empty())
            .when(!hidden.is_empty(), "stripped_positions", json!(hidden))
            .apply(variant);
        let fields = pieces.iter().enumerate().filter(|(_, ty)| *ty != "_");
        let fields = fields.map(|(at, ty)| {
            let field = Self::member(&id, &format!("{id}.{at}"), Kind::Field, &at.to_string());
            Self::typed_as(field, types.parse(ty))
        });
        fields.chain(once(variant)).collect()
    }

    /// The impls of a type: the items of its inherent impls, and its trait, auto-trait and
    /// blanket impls on the type itself.
    fn impls(page: &RustPage, types: &Types, symbol: Symbol) -> (Symbol, Vec<Read>) {
        let id = symbol.id.clone();
        let inherent = page.of("inherent").into_iter().flat_map(|block| {
            let (generics, ty) = Text(block.text("header")).impl_header();
            let (types, wheres) = (types.with(&Generic::list(generics)), block.text("where"));
            let ext = Ext::new()
                .text("impl_for", ty)
                .when(!generics.is_empty(), "impl_generics", json!(generics))
                .when(!wheres.is_empty(), "impl_where", json!(wheres));
            let items = block.items().into_iter();
            let items = items.filter_map(|item| Self::assoc(&types, &id, &ext, item, false));
            items.collect::<Vec<_>>()
        });
        let traits = page.of("trait").into_iter().filter_map(|block| {
            let (generics, rest) = Text(block.text("header")).impl_header();
            let (name, _) = Text(rest.trim_start_matches('!').trim_start()).around(" for ")?;
            let relation = rest
                .strip_prefix('!')
                .map_or("implements", |_| "not_implements");
            let ty = types.with(&Generic::list(generics)).parse(name);
            let items = block.items().into_iter();
            let items = items.map(|i| i.text("id").split_once('.').map_or("", |x| x.1).to_string());
            let assoc: Map<String, Value> = block
                .items()
                .into_iter()
                .filter(|i| i.text("id").starts_with("associatedtype."))
                .filter_map(|i| {
                    let heading = i.opt("heading")?;
                    let body = heading.trim_start_matches("type ").trim_end_matches(';');
                    let (name, ty) = body.split_once('=')?;
                    Some((name.trim().to_string(), Value::from(ty.trim())))
                })
                .collect();
            let entry = json!({"trait": name, "generics": generics,
                "where": block.text("where"), "items": items.collect::<Vec<_>>(),
                "assoc_types": assoc});
            Some((Self::supertype(relation, ty), entry))
        });
        let (supertypes, entries): (Vec<Supertype>, Vec<Value>) = traits.unzip();
        let auto = page.of("auto").into_iter().filter_map(|block| {
            let (_, rest) = Text(block.text("header")).impl_header();
            let (name, _) = Text(rest).around(" for ")?;
            (!name.starts_with('!')).then(|| name.to_string())
        });
        let negative = page.of("auto").into_iter().filter_map(|block| {
            let (_, rest) = Text(block.text("header")).impl_header();
            let (name, _) = Text(rest).around(" for ")?;
            name.strip_prefix('!').map(String::from)
        });
        let blanket = page
            .of("blanket")
            .into_iter()
            .map(|b| b.text("header").to_string());
        let ext = Ext::new().when(!entries.is_empty(), "trait_impls", Value::Array(entries));
        let ext = Self::listed(
            Self::listed(
                Self::listed(ext, "auto_traits", auto),
                "auto_traits_negative",
                negative,
            ),
            "blanket_impls",
            blanket,
        );
        let supertypes = symbol.supertypes.into_iter().chain(supertypes).collect();
        let symbol = ext.apply(Symbol {
            supertypes,
            ..symbol
        });
        (symbol, inherent.collect())
    }

    /// An item of a trait or impl at `path`, with the impl's `ext`: an associated type or
    /// constant, or a function or method. A heading that does not parse is a note; an item with
    /// no heading gives nothing.
    fn assoc(
        types: &Types,
        path: &str,
        ext: &Ext,
        item: Element<'_>,
        provided: bool,
    ) -> Option<Read> {
        let (id, heading) = (item.text("id"), item.opt("heading")?);
        let named = |word: &str, kind: Kind| {
            let body = heading
                .strip_prefix("pub ")
                .unwrap_or(heading)
                .trim_start_matches(word)
                .trim_end_matches(';')
                .trim();
            let name = Text(body).ident(false);
            let after = body[name.len()..].trim_start();
            (Symbol::new(format!("{path}::{name}"), kind, name), after)
        };
        let symbol = if id.starts_with("associatedtype.") {
            let (symbol, after) = named("type ", Kind::TypeAlias);
            match (after.strip_prefix(':'), after.strip_prefix('=')) {
                (Some(b), _) => Ext::new()
                    .texts("assoc_bounds", Text(b).split('+'))
                    .apply(symbol),
                (None, Some(ty)) => Self::typed_as(symbol, types.parse(ty.trim())),
                (None, None) => symbol,
            }
        } else if id.starts_with("associatedconstant.") {
            let (symbol, after) = named("const ", Kind::Constant);
            Self::constant(types, symbol, after)
        } else {
            let Some(c) = Callable::parse(heading) else {
                let name = id.split_once('.').map_or(id, |x| x.1);
                let gap = Self::gap(&format!("{path}::{name}"), "member signature not parsed");
                return Some(Err(gap));
            };
            let symbol = Symbol::new(format!("{path}::{}", c.name), Kind::Function, c.name);
            Self::callable(types, symbol, &c, item.text("where"))
        };
        let symbol = Symbol {
            parent: Some(path.to_string()),
            visibility: Visibility::Public,
            docs: item.docs(),
            deprecated: item.deprecation(),
            location: item.location(types.krate()),
            ..Self::modified(symbol, provided.then(|| "default".to_string()))
        };
        Some(Ok(ext.clone().apply(symbol)))
    }

    /// A function or method from its heading: its kind, signature, modifiers and receiver, and
    /// its generics.
    fn callable(types: &Types, symbol: Symbol, c: &Callable<'_>, wheres: &str) -> Symbol {
        let types = types.with(&c.generics);
        let mut receivers = c
            .params
            .iter()
            .filter_map(|p| Some((Text(p).receiver()?, p)));
        let receiver = receivers.next_back();
        let params = c.params.iter().filter(|p| Text(p).receiver().is_none());
        let signature = Signature {
            params: params.map(|p| Self::param(&types, p)).collect(),
            returns: c.ret.map(|r| types.parse(r)),
            throws: vec![],
        };
        let symbol = Symbol {
            kind: receiver.map_or(Kind::Function, |_| Kind::Method),
            signature: Some(signature),
            ..Self::modified(symbol, c.modifiers.iter().cloned())
        };
        let receiver = receiver.map(|(kind, text)| json!({"kind": kind, "text": text}));
        let symbol = Ext::new()
            .opt_value("self_receiver", receiver)
            .apply(symbol);
        Self::declared(&types, symbol, &c.generics, wheres)
    }

    /// One parameter: `name: Type`, or the variadic `...`.
    fn param(types: &Types, p: &str) -> Param {
        let (name, ty) = Text(p).colon().unwrap_or((p, ""));
        Param {
            name: name.trim_start_matches("mut ").to_string(),
            kind: if p == "..." {
                ParamKind::Variadic
            } else {
                ParamKind::Positional
            },
            ty: (!ty.is_empty()).then(|| types.parse(ty)),
            optional: false,
            default: None,
        }
    }

    /// A constant or static from the text after its name: its type and its value.
    fn constant(types: &Types, symbol: Symbol, after: &str) -> Symbol {
        let (ty, value) = Text(after).typed();
        Symbol {
            ty: (!ty.is_empty()).then(|| types.parse(ty)),
            value: value.map(String::from),
            ..symbol
        }
    }

    /// The symbol with its generic parameters. A where-clause predicate on a declared parameter
    /// adds its new bounds to it; the others are listed under `where`, and the const parameters'
    /// types under `const_params`.
    fn declared(types: &Types, symbol: Symbol, generics: &[Generic], wheres: &str) -> Symbol {
        let predicates = Text(wheres).predicates();
        let params = generics.iter().map(|g| {
            let more = predicates.iter().filter(|(lhs, _)| *lhs == g.name);
            let more = more.flat_map(|(_, bounds)| bounds).map(|b| types.parse(b));
            TypeParam {
                name: g.name.clone(),
                bounds: Self::adding(g.bounds.iter().map(|b| types.parse(b)).collect(), more),
                variance: None,
                default: g.default.as_deref().map(|d| types.parse(d)),
            }
        });
        let free = predicates
            .iter()
            .filter(|(lhs, _)| generics.iter().all(|g| g.name != *lhs));
        let free = free.map(|(lhs, bounds)| format!("{lhs}: {}", bounds.join(" + ")));
        let consts = generics
            .iter()
            .filter_map(|g| Some((g.name.clone(), g.konst.clone()?)));
        let consts: Map<String, Value> = consts.map(|(name, ty)| (name, Value::from(ty))).collect();
        let ext = Ext::new().when(!consts.is_empty(), "const_params", Value::Object(consts));
        let symbol = Symbol {
            type_params: params.collect(),
            ..symbol
        };
        Self::listed(ext, "where", free).apply(symbol)
    }

    /// The list with each reference added whose text it does not hold yet.
    fn adding(list: Vec<TypeRef>, refs: impl Iterator<Item = TypeRef>) -> Vec<TypeRef> {
        refs.fold(list, |list, r| {
            match list.iter().any(|x| x.text == r.text) {
                true => list,
                false => list.into_iter().chain([r]).collect(),
            }
        })
    }

    /// The entries with the texts under `key`, unless there are none.
    fn listed(ext: Ext, key: &str, items: impl Iterator<Item = String>) -> Ext {
        let items: Vec<String> = items.collect();
        if items.is_empty() {
            ext
        } else {
            ext.texts(key, items)
        }
    }

    /// The symbol with the attributes its source line carries. The item page leaves most of them
    /// out of its declaration, so the source page of the file is the only page that shows them.
    /// A function or method gets `must_use` among its modifiers, its enabled target features and
    /// the name it is exported under; a derive gets its helper attributes; a type gets its `repr`.
    fn marked(&self, symbol: Symbol) -> Symbol {
        let texts: Vec<String> = symbol
            .location
            .as_ref()
            .filter(|_| !symbol.ext.contains_key("location.held"))
            .and_then(|at| {
                let source = self.sources.iter().find(|src| src.file() == at.file)?;
                Some(source.attributes_above(at.line?))
            })
            .unwrap_or_default();
        let read: Vec<Attribute> = texts.iter().map(|text| Attribute::of(text)).collect();
        let callable = matches!(symbol.kind, Kind::Function | Kind::Method);
        let must_use = callable && read.iter().any(|a| a.name() == "must_use");
        let symbol = if must_use {
            Self::modified(symbol, ["must_use".to_string()])
        } else {
            symbol
        };
        let exported = read.iter().find_map(|a| Self::exported(a, &symbol.name));
        let exported = exported.filter(|_| callable);
        let features = read.iter().flat_map(|a| a.features());
        let features = features.filter(|_| callable).collect::<Vec<_>>();
        let helpers = read.iter().flat_map(|a| a.helpers()).collect::<Vec<_>>();
        let repr = read
            .iter()
            .filter(|a| a.name() == "repr")
            .flat_map(|a| a.arguments())
            .collect::<Vec<_>>();
        let ext = Ext::new();
        let ext = Self::listed(ext, "target_features", features.into_iter());
        let ext = Self::listed(ext, "exported_name", exported.into_iter());
        let ext = Self::listed(ext, "derive_helpers", helpers.into_iter());
        let ext = Self::listed(ext, "repr", repr.into_iter());
        ext.apply(symbol)
    }

    /// The name a function is exported under: its `export_name` value, or its own name when it
    /// is `no_mangle`.
    fn exported(attribute: &Attribute, name: &str) -> Option<String> {
        match attribute.name() {
            "no_mangle" => Some(name.to_string()),
            "export_name" => attribute.value(),
            _ => None,
        }
    }

    /// The symbol with the modifiers added after its own.
    fn modified(symbol: Symbol, words: impl IntoIterator<Item = String>) -> Symbol {
        let modifiers = symbol.modifiers.iter().cloned().chain(words).collect();
        Symbol {
            modifiers,
            ..symbol
        }
    }

    /// The symbol with its type.
    fn typed_as(symbol: Symbol, ty: TypeRef) -> Symbol {
        Symbol {
            ty: Some(ty),
            ..symbol
        }
    }

    /// A public symbol of the given id, kind and name under `parent`.
    fn member(parent: &str, id: &str, kind: Kind, name: &str) -> Symbol {
        Symbol {
            parent: Some(parent.to_string()),
            visibility: Visibility::Public,
            ..Symbol::new(id, kind, name)
        }
    }

    /// The symbol placed, unless it has a location of its own, in the file of its container's
    /// location, without a line and marked as derived: rustdoc links no source for fields,
    /// variants and re-exports, which are written in the file of the item or module holding them.
    fn derived(symbol: Symbol, container: Option<&Location>) -> Symbol {
        let Some(container) = container.filter(|_| symbol.location.is_none()) else {
            return symbol;
        };
        let location = Location {
            line: None,
            ..container.clone()
        };
        Ext::new().flag("location.derived", true).apply(Symbol {
            location: Some(location),
            ..symbol
        })
    }

    /// A field or variant, on the line of the item that holds it when that item's source link
    /// proves the member is there, and otherwise in the item's file with no line.
    fn held(symbol: Symbol, page: &RustPage) -> Symbol {
        match page.member_line() {
            Some(location) => Ext::new().flag("location.held", true).apply(Symbol {
                location: Some(location),
                ..symbol
            }),
            None => Self::derived(symbol, page.location().as_ref()),
        }
    }

    /// A supertype of the given relation.
    fn supertype(relation: &str, ty: TypeRef) -> Supertype {
        Supertype {
            relation: relation.into(),
            ty,
        }
    }

    /// A note on the symbol `id`.
    fn gap(id: &str, reason: &str) -> Unresolved {
        Unresolved {
            symbol: Some(id.to_string()),
            reason: reason.to_string(),
        }
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "convert.test.rs"]
mod tests;
