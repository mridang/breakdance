//! Builds the Go snapshot from the package pages. Each page gives its package, then each named
//! type with its fields, its interface methods and the methods whose receiver it is, then its
//! functions, then its constants and variables. What a page cannot say is noted against its
//! package: objects that do not read, and methods whose receiver type is not on the page.

use super::decl::{Code, Func, Named, Shape, TypeDecl, ValueDecl};
use super::model::{Object, Package};
use super::types::Types;
use crate::base::convert::names::OwnMatch;
use crate::base::convert::{Ext, Names, SnapshotBuilder};
use crate::model::{
    Deprecation, Kind, Location, Param, ParamKind, Signature, Snapshot, SourceInfo, Supertype,
    Symbol, TypeParam, TypeRef, Unresolved, Visibility,
};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::iter::once;

/// One conversion: the pages, and the names they declare.
pub(crate) struct Conversion<'a> {
    /// The pages, in input order.
    pages: &'a [Package],
    /// The module the import paths share, and the id of every type the pages declare.
    names: Names,
    /// The type each alias the pages declare stands for, by the alias's id, as written in its
    /// own declaration.
    aliases: BTreeMap<String, String>,
}

impl<'a> Conversion<'a> {
    /// The conversion of the pages.
    pub(crate) fn new(pages: &'a [Package]) -> Self {
        let declared = pages.iter().flat_map(|page| {
            let types: Vec<TypeDecl> = page
                .objects()
                .iter()
                .filter_map(Object::type_decl)
                .collect();
            types
                .into_iter()
                .map(|t| format!("{}.{}", page.path(), t.name))
        });
        let names = Names::new(&Self::module(pages)).with_own_match(OwnMatch::UnderOrSelf);
        let names = names.with_declared(declared);
        let aliases = Self::aliases(pages, &names);
        Self {
            pages,
            names,
            aliases,
        }
    }

    /// The type each alias without type parameters names, by the alias's id.
    fn aliases(pages: &[Package], names: &Names) -> BTreeMap<String, String> {
        let found = pages.iter().flat_map(|page| {
            page.objects().iter().filter_map(move |object| {
                let decl = object.type_decl()?;
                let Shape::Alias(text) = &decl.shape else {
                    return None;
                };
                let types = Types::new(names, object.page_path(), object.links());
                let id = format!("{}.{}", page.path(), decl.name);
                Some((id, types.read(text, &decl.scope()).text)).filter(|_| decl.tparams.is_empty())
            })
        });
        found.collect()
    }

    /// The type a name stands for once every alias on the way is followed, or none when the
    /// text is not the name of an alias. `type Chain = Base` with `type Base = int` is `int`: an
    /// alias is another name for the type, so the two are one type.
    fn followed(&self, text: &str) -> Option<String> {
        let mut found = self.aliases.get(text)?;
        for _ in 0..self.aliases.len() {
            match self.aliases.get(found) {
                Some(next) => found = next,
                None => break,
            }
        }
        Some(found.clone())
    }

    /// The module the import paths share: their longest common path, cut to the module root,
    /// which is three segments after a domain and four when the fourth is a major version.
    fn module(pages: &[Package]) -> String {
        let paths: Vec<Vec<&str>> = pages
            .iter()
            .map(|p| p.path().split('/').collect())
            .collect();
        let common = paths.iter().fold(paths[0].clone(), |common, path| {
            let shared = common.iter().zip(path).take_while(|(a, b)| a == b).count();
            common[..shared].to_vec()
        });
        let major = |s: &str| s.len() > 1 && s[1..].bytes().all(|b| b.is_ascii_digit());
        let root = match common.first() {
            Some(domain) if domain.contains('.') && common.len() > 3 => {
                3 + usize::from(common[3].starts_with('v') && major(common[3]))
            }
            _ => common.len(),
        };
        common[..root].join("/")
    }

    /// The snapshot of the pages, noting the module it inferred.
    pub(crate) fn snapshot(&self) -> Snapshot {
        let module = self.names.package();
        let inferred = (!module.is_empty()).then(|| Unresolved {
            symbol: None,
            reason: format!("module path not in input; inferred `{module}` from import paths"),
        });
        let (symbols, notes): (Vec<_>, Vec<_>) = self.pages.iter().map(|p| self.page(p)).unzip();
        let tool = self.pages.first().map_or("", Package::tool).to_string();
        let source = SourceInfo {
            tool,
            tool_version: None,
            format_version: None,
        };
        SnapshotBuilder::new("go", module)
            .source(source)
            .symbols(symbols.into_iter().flatten())
            .notes(notes.into_iter().flatten().chain(inferred))
            .keep_duplicate_notes()
            .build()
    }

    /// The symbols and notes of one page. A method goes with the first type of its receiver's
    /// name, and is noted when the page has no such type.
    fn page(&self, page: &Package) -> (Vec<Symbol>, Vec<Unresolved>) {
        let objects = page.objects();
        let types: Vec<(&Object, TypeDecl)> = objects
            .iter()
            .filter_map(|o| Some((o, o.type_decl()?)))
            .collect();
        let methods = objects.iter().filter(|o| o.kind() == "method");
        let methods: Vec<(&Object, Func)> =
            methods.filter_map(|o| Some((o, o.function()?))).collect();
        let first = |name: &str| types.iter().position(|(_, t)| t.name == name);
        let named = types.iter().enumerate().flat_map(|(at, (o, t))| {
            let own = methods
                .iter()
                .filter(move |(m, _)| first(m.owner()) == Some(at));
            let own = own.map(|(m, f)| self.function(page, m, f, Some(&t.name)));
            self.named(page, o, t).into_iter().chain(own)
        });
        let functions = objects.iter().filter(|o| o.kind() == "function");
        let functions =
            functions.filter_map(|o| Some(self.function(page, o, &o.function()?, None)));
        let values = objects.iter().flat_map(|o| {
            let values: Vec<Symbol> = o.values().iter().map(|v| self.value(page, o, v)).collect();
            values
        });
        let symbols = once(Self::package(page))
            .chain(named)
            .chain(functions)
            .chain(values);
        let orphans = methods.iter().filter(|(m, _)| first(m.owner()).is_none());
        let orphans = orphans
            .map(|(m, f)| format!("method {}: receiver type {} not on page", f.name, m.owner()));
        let notes = objects.iter().filter_map(Object::warning).chain(orphans);
        let notes = notes.map(|reason| Unresolved {
            symbol: Some(page.path().to_string()),
            reason,
        });
        (symbols.collect(), notes.collect())
    }

    /// The type reader of an object.
    fn types<'b>(&'b self, object: &'b Object) -> Types<'b> {
        Types::new(&self.names, object.page_path(), object.links())
    }

    /// A symbol of a page's package under `parent`, with the visibility the package has, the
    /// docs, and the deprecation a `Deprecated:` paragraph of the docs gives.
    fn symbol(page: &Package, id: &str, kind: Kind, parent: &str, docs: &str) -> Symbol {
        let (visibility, word) = match page.internal() {
            true => (Visibility::Internal, "internal"),
            false => (Visibility::Public, "public"),
        };
        let paragraphs = docs.split("\n\n").map(str::trim);
        let deprecated = paragraphs
            .filter_map(|p| p.strip_prefix("Deprecated:"))
            .next();
        let symbol = Symbol {
            parent: Some(parent.to_string()),
            visibility,
            docs: (!docs.trim().is_empty()).then(|| docs.trim_end().to_string()),
            deprecated: deprecated.map(|message| Deprecation {
                message: Some(message.trim().to_string()).filter(|m| !m.is_empty()),
                since: None,
                for_removal: false,
            }),
            ..Symbol::new(id, kind, id.rsplit('.').next().unwrap_or(id))
        };
        Ext::new().text("visibility", word).apply(symbol)
    }

    /// The package symbol, with the build environment HTML does not show.
    fn package(page: &Package) -> Symbol {
        let symbol = Symbol {
            name: page.name().to_string(),
            parent: None,
            ..Self::symbol(page, page.path(), Kind::Package, page.path(), page.doc())
        };
        let ext = Ext::new().text("goos", "").text("goarch", "");
        ext.text("tags", "").apply(symbol)
    }

    /// A named type, then its fields and its interface methods.
    fn named(&self, page: &Package, object: &Object, t: &TypeDecl) -> Vec<Symbol> {
        let (types, scope) = (self.types(object), t.scope());
        let location = object.location(self.names.package());
        let id = format!("{}.{}", page.path(), t.name);
        let (kind, word, ty) = match &t.shape {
            Shape::Alias(text) => (Kind::TypeAlias, "alias", Some(text)),
            Shape::Defined(text) => (Kind::TypeAlias, "defined", Some(text)),
            Shape::Struct(_) => (Kind::Struct, "struct", None),
            Shape::Interface(_) => (Kind::Interface, "interface", None),
        };
        let embeds = t.embeds().into_iter().map(|embed| Supertype {
            relation: "embeds".into(),
            ty: types.read(&embed, &scope),
        });
        let sealed = t.sealed.then(|| "sealed".to_string());
        let symbol = Symbol {
            modifiers: ty
                .map(|_| word.to_string())
                .into_iter()
                .chain(sealed)
                .collect(),
            ty: ty.map(|text| {
                let read = types.read(text, &scope);
                match self.followed(&read.text) {
                    Some(target) => types.reference(&target, &scope),
                    None => read,
                }
            }),
            supertypes: embeds.collect(),
            type_params: Self::type_params(&types, &t.tparams, &scope),
            location: location.clone(),
            ..Self::symbol(page, &id, kind, page.path(), object.docs())
        };
        let member = |name: &str, kind| {
            let symbol = Self::symbol(page, &format!("{id}.{name}"), kind, &id, "");
            Self::derived(symbol, location.as_ref())
        };
        let fields = t.fields().into_iter().map(|f| {
            let field = Symbol {
                ty: Some(types.read(&f.ty, &scope)),
                ..member(&f.name, Kind::Field)
            };
            let tag = Some(f.tag).filter(|tag| !tag.is_empty());
            let ext = Ext::new().text_opt("tag", tag);
            ext.flag("embedded", f.embedded).apply(field)
        });
        let receiver = match scope.is_empty() {
            true => id.clone(),
            false => format!("{id}[{}]", scope.join(", ")),
        };
        let methods = t.methods().into_iter().map(|f| {
            let (signature, ext) = Self::signature(&types, &f, &scope);
            let method = Symbol {
                signature: Some(signature),
                ..member(&f.name, Kind::Method)
            };
            let ext = ext.text("recv", receiver.as_str());
            ext.flag("interfaceMethod", true).apply(method)
        });
        let set = Some(t.type_set().join(" ; ")).filter(|set| !set.is_empty());
        let underlying = t.underlying().map(|text| types.read(&text, &scope).text);
        let ext = Ext::new().text("kind", word).text_opt("typeSet", set);
        let ext = ext.text_opt("underlying", underlying);
        let symbol = ext.apply(symbol);
        once(symbol).chain(fields).chain(methods).collect()
    }

    /// A function, or a method of the type `owner` with its receiver.
    fn function(&self, page: &Package, object: &Object, f: &Func, owner: Option<&str>) -> Symbol {
        let (types, scope, path) = (self.types(object), f.scope(), object.page_path());
        let parent = owner.map_or(path.to_string(), |owner| format!("{path}.{owner}"));
        let kind = owner.map_or(Kind::Function, |_| Kind::Method);
        let (signature, ext) = Self::signature(&types, f, &scope);
        let id = format!("{parent}.{}", f.name);
        let symbol = Symbol {
            signature: Some(signature),
            location: object.location(self.names.package()),
            ..Self::symbol(page, &id, kind, &parent, object.docs())
        };
        let Some(_) = owner else {
            let type_params = Self::type_params(&types, &f.tparams, &scope);
            return ext.apply(Symbol {
                type_params,
                ..symbol
            });
        };
        let receiver = f.receiver.as_deref().map(|r| types.read(r, &scope).text);
        let receiver = receiver.unwrap_or_default();
        let pointer = f.receiver.as_deref().is_some_and(|r| r.starts_with('*'));
        let bare = receiver.trim_start_matches('*').split('[').next();
        let ext = ext.text_opt("recv", Some(&receiver).filter(|r| !r.is_empty()));
        let ext = ext.text("receiver", &receiver).flag("ptrRecv", pointer);
        let modifiers = pointer.then(|| "pointer-receiver".to_string());
        ext.flag("promoted", bare != Some(parent.as_str()))
            .apply(Symbol {
                modifiers: modifiers.into_iter().collect(),
                ..symbol
            })
    }

    /// A constant or variable. Without a type, its type is the untyped kind of its literal. A
    /// variable whose value is a function literal has that function's signature instead, and its
    /// body is not kept, so editing the body is not an API change.
    fn value(&self, page: &Package, object: &Object, v: &ValueDecl) -> Symbol {
        let (types, path) = (self.types(object), object.page_path());
        let kind = if v.kind == "const" {
            Kind::Constant
        } else {
            Kind::Variable
        };
        let id = format!("{path}.{}", v.name);
        let base = Self::symbol(page, &id, kind, path, object.value_docs());
        let value = match Func::literal(&v.value) {
            Some(func) => {
                let (signature, ext) = Self::signature(&types, &func, &[]);
                ext.apply(Symbol {
                    signature: Some(signature),
                    ..base
                })
            }
            None => {
                let ty = match (v.ty.is_empty(), v.kind == "const") {
                    (false, _) => types.read(&v.ty, &[]),
                    (true, true) => types.reference(v.untyped(), &[]),
                    (true, false) => match v.inferred().as_str() {
                        "" => types.reference("", &[]),
                        inferred => types.read(inferred, &[]),
                    },
                };
                Symbol {
                    ty: Some(ty),
                    value: Some(v.value.clone()).filter(|value| !value.is_empty()),
                    ..base
                }
            }
        };
        let location = object
            .location(self.names.package())
            .or_else(|| page.sole_file(self.names.package()));
        let value = Self::derived(value, location.as_ref());
        Ext::new().text("kind", v.kind).apply(value)
    }

    /// The symbol placed in the file of its container's location, without a line and marked as
    /// derived: pkgsite links no source for fields, interface methods, or the constants and
    /// variables listed under a type or function, which are written in that heading's file.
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

    /// The type parameters of a list, each bound by the terms of its constraint's union.
    fn type_params(types: &Types<'_>, params: &[Named], scope: &[String]) -> Vec<TypeParam> {
        let param = |p: &Named| TypeParam {
            name: p.name.clone(),
            bounds: Code(&Code(&p.ty).one_line())
                .split('|')
                .iter()
                .map(|b| types.read(b, scope))
                .collect(),
            variance: None,
            default: None,
        };
        params.iter().map(param).collect()
    }

    /// The signature of a function, and its ext entries: the variadic flag with the variadic
    /// parameter's slice type, and the results. Several results return their tuple.
    fn signature(types: &Types<'_>, f: &Func, scope: &[String]) -> (Signature, Ext) {
        let (variadic, last) = (f.variadic(), f.params.len().saturating_sub(1));
        let param = |(at, p): (usize, &Named)| {
            let spread = variadic && at == last;
            let ty = p.ty.strip_prefix("...").filter(|_| spread).unwrap_or(&p.ty);
            Param {
                name: Some(p.name.clone())
                    .filter(|n| !n.is_empty())
                    .unwrap_or("_".into()),
                kind: if spread {
                    ParamKind::Variadic
                } else {
                    ParamKind::Positional
                },
                ty: Some(types.read(ty, scope)),
                optional: spread,
                default: None,
            }
        };
        let params: Vec<Param> = f.params.iter().enumerate().map(param).collect();
        let results: Vec<TypeRef> = f.results.iter().map(|r| types.read(&r.ty, scope)).collect();
        let listed = f
            .results
            .iter()
            .zip(&results)
            .map(|(r, t)| match r.name.as_str() {
                "" => json!({"type": t.text}),
                name => json!({"name": name, "type": t.text}),
            });
        let listed: Vec<Value> = listed.collect();
        let spread = params
            .last()
            .and_then(|p| p.ty.as_ref())
            .filter(|_| variadic);
        let ext = Ext::new().flag("variadic", variadic);
        let ext = ext.text_opt("variadicParamType", spread.map(|t| format!("[]{}", t.text)));
        let ext = ext.opt_value(
            "results",
            (!listed.is_empty()).then_some(Value::Array(listed)),
        );
        let texts: Vec<&str> = results.iter().map(|t| t.text.as_str()).collect();
        let returns = match results.as_slice() {
            [] => None,
            [only] => Some(only.clone()),
            many => Some(TypeRef {
                args: many.to_vec(),
                ..TypeRef::text(format!("({})", texts.join(", ")))
            }),
        };
        let signature = Signature {
            params,
            returns,
            throws: vec![],
        };
        (signature, ext)
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "convert.test.rs"]
mod tests;
