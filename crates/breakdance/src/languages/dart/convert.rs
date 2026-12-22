//! Builds the Dart snapshot of one package: the package symbol, each declaration followed by its
//! members, the typedefs, the stubs of library-private names, and the entry library's functions,
//! accessors and variables. A getter or setter that a field or enum case of the same name stands
//! for is kept aside on its owner. Type parameters are marked in their owner and its members.
//! Each symbol is located where its page's source link points; a member without one takes its
//! owner's file, and the package, without one, the file its library's import names.

use super::parsers::dartdoc::item::{Item, Role};
use super::parsers::dartdoc::page::{DartPage, PageKind, Row};
use super::parsers::dartdoc::site::Site;
use super::types::Types;
use crate::base::convert::{Ext, Scope, SnapshotBuilder};
use crate::model::{
    Deprecation, Kind, Location, Param, ParamKind, Signature, Snapshot, SourceInfo, Supertype,
    Symbol, TypeParam, Visibility,
};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::iter::{once, successors};

/// One conversion: the pages, and the type reader their declarations and links make.
pub(crate) struct Conversion<'a> {
    /// The pages of the package.
    site: &'a Site,
    /// Reads type text against the package's declarations and links.
    types: Types,
}

impl<'a> Conversion<'a> {
    /// The declaration kinds in the order the snapshot lists them.
    const KINDS: [&'static str; 5] = ["class", "mixin", "enum", "extension", "extension-type"];

    /// The modifiers a declaration's badges name, in the order the snapshot lists them.
    const MODIFIERS: &'static str = "abstract sealed base final interface mixin";

    /// The `ext` key that marks a location whose file is derived rather than linked.
    const DERIVED: &'static str = "location.derived";

    /// The conversion of a package's pages.
    pub(crate) fn new(site: &'a Site) -> Self {
        let stubs = site
            .stubs()
            .into_iter()
            .map(|n| format!("{}#{n}", site.prefix()));
        let ids = site.declared_ids().into_iter().chain(stubs);
        Self {
            types: Types::new(site.package(), ids, site.referenced()),
            site,
        }
    }

    /// The snapshot of the package, with the notes its pages leave.
    pub(crate) fn snapshot(&self) -> Snapshot {
        let declarations = self.site.declarations();
        let declarations = Self::KINDS.into_iter().flat_map(|kind| {
            let pages = declarations.iter();
            let pages = pages.filter(move |page| page.kind() == PageKind::Declaration(kind));
            pages.flat_map(|p| self.declaration(p)).collect::<Vec<_>>()
        });
        let libraries = self.site.libraries().into_iter();
        let typedefs = libraries.flat_map(|page| {
            let rows = Site::typedefs_of(page).into_iter();
            let typedefs = rows.map(move |row| self.typedef(page, row));
            typedefs.collect::<Vec<_>>()
        });
        let stubs = self.site.stubs().into_iter().map(|name| self.stub(&name));
        let symbols = once(self.package()).chain(declarations);
        SnapshotBuilder::new("dart", self.site.package())
            .source(SourceInfo {
                tool: "dartdoc-html (dart doc output)".into(),
                tool_version: None,
                format_version: None,
            })
            .symbols(symbols.chain(typedefs).chain(stubs))
            .symbols(self.top_level())
            .notes(self.site.notes())
            .keep_duplicate_notes()
            .map_symbols(|symbols| Self::located(Scope::mark_all(symbols)))
            .build()
    }

    /// The package symbol: the entry file and the libraries each type it names comes from.
    fn package(&self) -> Symbol {
        let symbol = Symbol {
            visibility: Visibility::Public,
            location: self.site.library_location(),
            ..Symbol::new(self.site.prefix(), Kind::Package, self.site.package())
        };
        let referenced: Map<String, Value> = (self.site.referenced().into_iter())
            .map(|(name, libraries)| (name, json!(libraries)))
            .collect();
        Ext::new()
            .text("entry", format!("lib/{}", self.site.file()))
            .value("exports", json!([]))
            .value("referencedTypes", Value::Object(referenced))
            .apply(symbol)
    }

    /// A declaration's symbol, then its members'. A class badged `interface` is an interface.
    fn declaration(&self, page: &DartPage) -> Vec<Symbol> {
        let PageKind::Declaration(word) = page.kind() else {
            return vec![];
        };
        let features = page.features();
        let kind = match word {
            "class" if features.iter().any(|f| f == "interface") => Kind::Interface,
            "class" => Kind::Class,
            "mixin" => Kind::Mixin,
            "enum" => Kind::Enum,
            "extension" => Kind::Extension,
            _ => Kind::Other,
        };
        let id = self.site.id(page.dir(), page.name());
        let (members, deduped) = self.members(&self.site.members(page), &id, page.name());
        let modifiers = Self::MODIFIERS.split_whitespace();
        let modifiers = modifiers.filter(|m| features.iter().any(|f| f == m));
        let symbol = Symbol {
            type_params: self.type_params(page.type_params()),
            supertypes: self.supertypes(page),
            modifiers: modifiers.map(String::from).collect(),
            location: page.location(),
            ..Self::described(
                Symbol::new(&id, kind, page.name()),
                vec![],
                page.docs(),
                false,
            )
        };
        let extension_type = word == "extension-type";
        let ext = Ext::new()
            .text("kind", word)
            .when(extension_type, "dartKind", json!("extension_type"))
            .text("declaredIn", self.site.prefix_of(page.dir()))
            .opt_value("dedupedMembers", deduped);
        once(ext.apply(symbol)).chain(members).collect()
    }

    /// The supertypes of a declaration: the superclass its inheritance chain names before
    /// itself, then the types it implements, mixes in, is constrained to and, for an extension,
    /// the type it extends.
    fn supertypes(&self, page: &DartPage) -> Vec<Supertype> {
        let chains = page.supers("Inheritance").into_iter();
        let superclass = chains
            .into_iter()
            .find(|c| c.len() >= 3)
            .map(|c| c[c.len() - 2]);
        let listed = [
            ("implements", "Implemented types"),
            ("with", "Mixed in types"),
            ("on", "Superclass constraints"),
            ("on", "on"),
        ];
        let listed = listed.into_iter().flat_map(|(relation, label)| {
            let types = page.supers(label).concat().into_iter();
            types.map(move |t| (relation, t)).collect::<Vec<_>>()
        });
        let all = superclass.map(|t| ("extends", t)).into_iter().chain(listed);
        all.map(|(relation, t)| Supertype {
            relation: relation.into(),
            ty: self.types.parse(t.text()),
        })
        .collect()
    }

    /// The members of a declaration, by kind: fields, enum cases, getters, setters, methods and
    /// constructors. A getter or setter named like a field or enum case is kept aside, under
    /// `dedupedMembers` of its owner.
    fn members(&self, items: &[Item<'_>], owner: &str, name: &str) -> (Vec<Symbol>, Option<Value>) {
        let of = |role: Role| items.iter().filter(move |i| i.role == role).copied();
        let fields: Vec<_> = items.iter().filter(|i| i.stored()).copied().collect();
        let cases: BTreeSet<&str> = of(Role::EnumCase).map(|c| c.name()).collect();
        let named: BTreeSet<&str> = fields.iter().map(Item::name).chain(cases.clone()).collect();
        let accessors = [("getters", Role::Getter), ("setters", Role::Setter)].into_iter();
        let accessors = accessors.flat_map(|(section, role)| of(role).map(move |i| (section, i)));
        let deduped: Vec<Value> = accessors
            .filter(|(_, i)| named.contains(i.name()))
            .map(|(section, i)| json!({"section": section, "member": self.raw(i)}))
            .collect();
        let kept = |role: Role| of(role).filter(|i| !named.contains(i.name()));
        let id = |i: &Item<'_>| format!("{owner}.{}", i.name());
        let parent = Some(owner);
        let symbols = (fields.iter())
            .filter(|f| !cases.contains(f.name()))
            .map(|f| self.field(*f, id(f), parent))
            .chain(of(Role::EnumCase).map(|c| self.case(c, &fields, id(&c), owner, name)))
            .chain(kept(Role::Getter).map(|g| self.getter(g, id(&g), parent)))
            .chain(kept(Role::Setter).map(|s| self.setter(s, id(&s) + "=", parent)))
            .chain(of(Role::Method).map(|m| self.callable(m, id(&m), Kind::Method, parent)))
            .chain(of(Role::Constructor).map(|c| self.constructor(c, id(&c), parent)));
        let deduped = (!deduped.is_empty()).then_some(Value::Array(deduped));
        (symbols.collect(), deduped)
    }

    /// The functions, getters, setters and variables of every library, each with the library
    /// that declares it.
    fn top_level(&self) -> Vec<Symbol> {
        let libraries = self.site.libraries().into_iter();
        libraries
            .flat_map(|page| self.library_members(page))
            .collect()
    }

    /// The functions, getters, setters and variables of one library.
    fn library_members(&self, page: &DartPage) -> Vec<Symbol> {
        let items = self.site.top_level_of(page);
        let of = |role: Role| items.iter().filter(move |i| i.role == role).copied();
        let id = |i: &Item<'_>| self.site.id(page.dir(), i.name());
        let accessor = Ext::new().flag("topLevelVariable", true);
        let functions =
            of(Role::Method).map(|f| (Ext::new(), self.callable(f, id(&f), Kind::Function, None)));
        let getters = of(Role::Getter).map(|g| (accessor.clone(), self.getter(g, id(&g), None)));
        let setters =
            of(Role::Setter).map(|s| (accessor.clone(), self.setter(s, id(&s) + "=", None)));
        let fields = items.iter().filter(|i| i.stored());
        let fields = fields.map(|v| (Ext::new(), self.field(*v, id(v), None)));
        let all = functions.chain(getters).chain(setters).chain(fields);
        let declared = |ext: Ext| ext.text("declaredIn", self.site.prefix_of(page.dir()));
        all.map(|(ext, symbol)| declared(ext).apply(symbol))
            .collect()
    }

    /// A typedef of a library, with the type it aliases.
    fn typedef(&self, page: &DartPage, row: Row<'_>) -> Symbol {
        let aliased = row.first_signature().map_or("", |s| s.text());
        let aliased = aliased.trim_start_matches('=').trim();
        let id = self.site.id(page.dir(), row.shown());
        let symbol = Symbol::new(id, Kind::TypeAlias, row.shown());
        Symbol {
            ty: Some(self.types.parse(aliased)),
            location: self.site.location(page.name(), row.shown()),
            ..Self::described(symbol, vec![], row.docs(), false)
        }
    }

    /// The stub of a library-private name the public API names, which is not documented.
    fn stub(&self, name: &str) -> Symbol {
        let symbol = Symbol::new(format!("{}#{name}", self.site.prefix()), Kind::Class, name);
        let symbol = Self::described(symbol, vec![], None, false);
        Ext::new()
            .text("kind", "class")
            .value("exported", json!(false))
            .text("declaredIn", self.site.prefix())
            .apply(symbol)
    }

    /// What every member's symbol shares: its parent, annotations, docs and deprecation, and a
    /// field's initializer.
    fn member(&self, item: Item<'_>, id: String, kind: Kind, parent: Option<&str>) -> Symbol {
        let symbol = Symbol {
            parent: parent.map(String::from),
            location: item.location(),
            ..Symbol::new(id, kind, item.name())
        };
        let symbol = Self::described(symbol, item.annotations(), item.docs(), item.deprecated());
        let init = item.field().1.filter(|_| item.stored());
        Ext::new().text_opt("initializer", init).apply(symbol)
    }

    /// A field, variable or constant: its type, its value and its badges. A constant of the
    /// library, or a static one of a declaration, is a constant.
    fn field(&self, item: Item<'_>, id: String, parent: Option<&str>) -> Symbol {
        let (ty, init) = item.field();
        let constant = item.role == Role::Constant;
        let kind = match (item.top(), constant) {
            (true, true) => Kind::Constant,
            (true, false) => Kind::Variable,
            (false, true) if item.is_static() => Kind::Constant,
            _ => Kind::Field,
        };
        let badges = [
            (item.is_static(), "static"),
            (item.has("final"), "final"),
            (constant, "const"),
            (item.has("late"), "late"),
        ];
        Symbol {
            modifiers: Self::modifiers(&badges),
            ty: ty.map(|t| self.types.parse(t)),
            value: init.map(String::from).or_else(|| item.declared_value()),
            ..self.member(item, id, kind, parent)
        }
    }

    /// An enum case, typed by its enum. A field of the same name gives its docs and its value.
    fn case(
        &self,
        item: Item<'_>,
        fields: &[Item<'_>],
        id: String,
        owner: &str,
        name: &str,
    ) -> Symbol {
        let field = fields.iter().find(|f| f.name() == item.name()).copied();
        let symbol = self.member(field.unwrap_or(item), id, Kind::EnumCase, Some(owner));
        let ty = self.types.parse(name);
        let init = field.and_then(|f| f.field().1);
        Symbol {
            ty: Some(crate::model::TypeRef {
                nullable: Some(false),
                ..ty
            }),
            value: item.call().or(init).map(String::from),
            ..symbol
        }
    }

    /// A callable: its type parameters, its signature and its static and abstract badges.
    fn callable(&self, item: Item<'_>, id: String, kind: Kind, parent: Option<&str>) -> Symbol {
        let params = item.params(&self.types);
        let listed: Vec<Value> = (params.iter())
            .map(|p| json!({"name": p.name, "kind": Self::param_kind(p)}))
            .collect();
        let badges = [
            (item.is_static(), "static"),
            (item.is_abstract(), "abstract"),
        ];
        let symbol = Symbol {
            type_params: self.type_params(item.type_params()),
            modifiers: Self::modifiers(&badges),
            signature: Some(Signature {
                returns: item.returns().map(|t| self.types.parse(t)),
                params,
                throws: vec![],
            }),
            ..self.member(item, id, kind, parent)
        };
        let listed = (!listed.is_empty()).then_some(Value::Array(listed));
        Ext::new().opt_value("parameters", listed).apply(symbol)
    }

    /// A getter: a property typed by its return type.
    fn getter(&self, item: Item<'_>, id: String, parent: Option<&str>) -> Symbol {
        let symbol = self.callable(item, id, Kind::Property, parent);
        let ty = symbol.signature.as_ref().and_then(|s| s.returns.clone());
        Self::accessor(symbol, ty, "get")
    }

    /// A setter: a property typed by its parameter.
    fn setter(&self, item: Item<'_>, id: String, parent: Option<&str>) -> Symbol {
        let symbol = self.callable(item, id, Kind::Property, parent);
        let params = symbol.signature.as_ref().map(|s| s.params.as_slice());
        let ty = params.and_then(|p| p.first()).and_then(|p| p.ty.clone());
        Self::accessor(symbol, ty, "set")
    }

    /// An accessor's property with its type and its `get` or `set` keyword.
    fn accessor(symbol: Symbol, ty: Option<crate::model::TypeRef>, keyword: &str) -> Symbol {
        Symbol {
            modifiers: [symbol.modifiers.as_slice(), &[keyword.into()]].concat(),
            ty,
            ..symbol
        }
    }

    /// A constructor: `factory` and `const` when it is one.
    fn constructor(&self, item: Item<'_>, id: String, parent: Option<&str>) -> Symbol {
        let symbol = self.callable(item, id, Kind::Constructor, parent);
        let factory = item.factory();
        let badge = Self::modifiers(&[(factory, "factory"), (item.has("const"), "const")]);
        let symbol = Symbol {
            modifiers: [symbol.modifiers.clone(), badge].concat(),
            ..symbol
        };
        let made = if factory { "factory" } else { "generative" };
        Ext::new().text("ctorKind", made).apply(symbol)
    }

    /// A getter or setter as the page writes it: its name, docs, badges and signature.
    fn raw(&self, item: Item<'_>) -> Value {
        let params = item.params(&self.types).into_iter().map(|p| {
            let ty = p.ty.as_ref().map(|t| &t.text);
            let kind = Self::param_kind(&p);
            Self::object(json!({"name": p.name, "kind": kind, "type": ty, "default": p.default}))
        });
        let tparams = item.type_params().into_iter();
        let tparams: Vec<_> = tparams
            .map(|(name, bound)| Self::object(json!({"name": name, "bound": bound})))
            .collect();
        let annotations = item.annotations();
        Self::object(json!({
            "name": item.name(),
            "doc": item.docs(),
            "deprecated": item.deprecated().then_some(true),
            "typeParameters": (!tparams.is_empty()).then_some(tparams),
            "static": item.is_static().then_some(true),
            "abstract": item.has("abstract").then_some(true),
            "annotations": (!annotations.is_empty()).then_some(annotations),
            "parameters": params.collect::<Vec<_>>(),
            "returnType": item.returns(),
        }))
    }

    /// The symbols with each one that has no location given the file of its nearest ancestor that
    /// has one, with no line, and marked derived when that ancestor's file is. The package is no
    /// such ancestor: its file is the entry library's, and a symbol that library exports may be
    /// declared in another. A member whose page has no source link, or that has no page, has no
    /// location of its own.
    fn located(symbols: Vec<Symbol>) -> Vec<Symbol> {
        let symbols = Self::declared_at_owner(symbols);
        let by_id: BTreeMap<&str, &Symbol> = symbols.iter().map(|s| (s.id.as_str(), s)).collect();
        let inherited: Vec<Option<(Location, bool)>> = symbols
            .iter()
            .map(|s| {
                s.location.is_none().then_some(())?;
                let ancestors = successors(s.parent.as_deref(), |p| {
                    by_id.get(p).and_then(|parent| parent.parent.as_deref())
                });
                let owner = ancestors
                    .filter_map(|p| by_id.get(p))
                    .filter(|parent| parent.kind != Kind::Package)
                    .find(|parent| parent.location.is_some())?;
                let location = Location {
                    line: None,
                    ..owner.location.clone()?
                };
                let derived = owner.ext.get(Self::DERIVED) == Some(&Value::Bool(true));
                Some((location, derived))
            })
            .collect();
        symbols
            .into_iter()
            .zip(inherited)
            .map(|(s, inherited)| match inherited {
                Some((location, derived)) => {
                    let symbol = Symbol {
                        location: Some(location),
                        ..s
                    };
                    Ext::new().flag(Self::DERIVED, derived).apply(symbol)
                }
                None => s,
            })
            .collect()
    }

    /// The symbols with each synthesized member placed at its owner's declaration: an enum's
    /// `values`, and the representation field of an extension type. dartdoc links their pages to
    /// line 1 of the file, which is a different declaration, so the owner's location is used.
    fn declared_at_owner(symbols: Vec<Symbol>) -> Vec<Symbol> {
        let owners: BTreeMap<String, Symbol> = symbols
            .iter()
            .filter(|s| {
                s.kind == Kind::Enum || s.ext.get("dartKind") == Some(&json!("extension_type"))
            })
            .map(|s| (s.id.clone(), s.clone()))
            .collect();
        symbols
            .into_iter()
            .map(|s| {
                let owner = s.parent.as_deref().and_then(|p| owners.get(p));
                let synthesized = owner.is_some_and(|o| {
                    (o.kind == Kind::Enum && s.name == "values")
                        || (o.kind != Kind::Enum && s.kind == Kind::Field)
                });
                match owner
                    .and_then(|o| o.location.clone())
                    .filter(|_| synthesized)
                {
                    Some(location) => Symbol {
                        location: Some(location),
                        ..s
                    },
                    None => s,
                }
            })
            .collect()
    }

    /// An object without its null fields.
    fn object(value: Value) -> Value {
        let fields = value.as_object().into_iter().flatten();
        let fields = fields.filter(|(_, v)| !v.is_null());
        Value::Object(fields.map(|(k, v)| (k.clone(), v.clone())).collect())
    }

    /// The name a parameter's kind is written under.
    fn param_kind(p: &Param) -> &'static str {
        match (p.kind, p.optional) {
            (ParamKind::KeywordOnly, true) => "optionalNamed",
            (ParamKind::KeywordOnly, false) => "requiredNamed",
            (_, true) => "optionalPositional",
            (_, false) => "requiredPositional",
        }
    }

    /// The type parameters, with their bounds.
    fn type_params(&self, params: Vec<(&str, Option<&str>)>) -> Vec<TypeParam> {
        let params = params.into_iter();
        params
            .map(|(name, bound)| TypeParam {
                name: name.to_string(),
                bounds: bound.map(|b| self.types.parse(b)).into_iter().collect(),
                variance: None,
                default: None,
            })
            .collect()
    }

    /// The modifiers whose condition holds, in order.
    fn modifiers(badges: &[(bool, &str)]) -> Vec<String> {
        let on = badges.iter().filter(|(on, _)| *on);
        on.map(|(_, word)| word.to_string()).collect()
    }

    /// The symbol with its annotations, docs and deprecation, the visibility its name's `_` parts
    /// and a `protected` annotation give it, and its docs as written under `doc`.
    fn described(
        symbol: Symbol,
        annotations: Vec<String>,
        docs: Option<String>,
        deprecated: bool,
    ) -> Symbol {
        let named = |names: &[&str]| annotations.iter().any(|a| names.contains(&Self::bare(a)));
        let visibility = match symbol.name.split('.').any(|p| p.starts_with('_')) {
            true => Visibility::Private,
            false if named(&["protected"]) => Visibility::Protected,
            false => Visibility::Public,
        };
        let internal = named(&["internal", "visibleForTesting"]);
        let use_result = named(&["useResult"]);
        let symbol = Symbol {
            visibility,
            docs: docs.as_deref().and_then(Self::uncommented),
            deprecated: Self::deprecation(&annotations, deprecated),
            internal,
            annotations,
            ..symbol
        };
        Ext::new()
            .text_opt("doc", docs)
            .flag("use_result", use_result)
            .apply(symbol)
    }

    /// The text of `///` lines without their markers, or none when nothing is left.
    fn uncommented(raw: &str) -> Option<String> {
        let lines = raw.lines().map(|line| {
            let line = line.trim_start();
            let rest = line.strip_prefix("///").unwrap_or(line);
            rest.strip_prefix(' ').unwrap_or(rest)
        });
        let text = lines.collect::<Vec<_>>().join("\n");
        let text = text.trim();
        (!text.is_empty()).then(|| text.to_string())
    }

    /// The deprecation a `deprecated` badge or a `Deprecated` annotation records, with the
    /// annotation's message.
    fn deprecation(annotations: &[String], deprecated: bool) -> Option<Deprecation> {
        let annotation = (annotations.iter())
            .find(|a| Self::bare(a) == "Deprecated" || a.as_str() == "deprecated");
        (deprecated || annotation.is_some()).then(|| Deprecation {
            message: annotation.and_then(|a| Self::message(&a[a.find('(')? + 1..])),
            since: None,
            for_removal: false,
        })
    }

    /// An annotation's name, without its arguments and its library prefix.
    fn bare(annotation: &str) -> &str {
        let name = annotation.split('(').next().unwrap_or(annotation).trim();
        name.rsplit('.').next().unwrap_or(name)
    }

    /// The text of the string literal an annotation's arguments start with.
    fn message(args: &str) -> Option<String> {
        let args = args.trim().trim_start_matches("message:").trim();
        let args = args.strip_prefix('r').unwrap_or(args);
        let quote = args.chars().next().filter(|c| ['\'', '"'].contains(c))?;
        let rest = &args[1..];
        Some(rest[..rest.find(quote)?].to_string())
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "convert.test.rs"]
mod tests;
