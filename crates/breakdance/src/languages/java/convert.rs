//! Builds the Java snapshot from the class pages: each page gives its type, then its record
//! components and member details. Ids are names (`Type#name(erasedParams)` for a method), the
//! visibility is the first of the modifiers, implicit supertypes are left out and an external one
//! is noted, and every symbol lists in `ext["html_omits"]` what the HTML cannot give for it.

use super::parsers::javadoc::page::{ClassPage, Constants, Item};
use super::types::{Parameter, Types};
use crate::base::convert::{Ext, Scope, SnapshotBuilder};
use crate::model::{
    Deprecation, Kind, Origin, Param, ParamKind, Signature, Snapshot, SourceInfo, Supertype,
    Symbol, TypeParam, TypeRef, Unresolved, Visibility,
};
use serde_json::json;
use std::collections::BTreeMap;
use std::iter::successors;

/// One conversion: the class pages, the constants page values, and the type reader of the ids.
pub(crate) struct Conversion<'a> {
    /// The class pages, in input order.
    pages: &'a [ClassPage],
    /// The constant values, when the input has a constants page.
    constants: Option<Constants>,
    /// Reads type text against the ids outside `java.` and `jdk.`, which resolve as builtins.
    types: Types,
    /// The type parameter names each type declares, by id.
    params: BTreeMap<String, Vec<String>>,
}

impl<'a> Conversion<'a> {
    /// The conversion of the class pages, with the constants page values when there are any.
    pub(crate) fn new(pages: &'a [ClassPage], constants: Option<Constants>) -> Self {
        let ids = pages.iter().map(|page| page.id().to_string());
        let declared = ids.filter(|id| !id.starts_with("java.") && !id.starts_with("jdk."));
        let names = |p: &ClassPage| p.decl().type_params().into_iter().map(|(n, _)| n).collect();
        Self {
            types: Types::new(&Self::package(pages), declared),
            params: pages.iter().map(|p| (p.id().into(), names(p))).collect(),
            pages,
            constants,
        }
    }

    /// The longest package prefix every top-level type shares. A type's package is the segments
    /// of its id before the first one that starts with an uppercase letter.
    fn package(pages: &[ClassPage]) -> String {
        pages
            .iter()
            .filter(|page| !page.nested())
            .map(|page| {
                let segments = page.id().split('.').filter(|s| !s.is_empty());
                let package = segments.take_while(|s| !s.starts_with(char::is_uppercase));
                package.map(String::from).collect::<Vec<_>>()
            })
            .reduce(|common, package| {
                let shared = common.iter().zip(&package).take_while(|(a, b)| a == b);
                shared.map(|(a, _)| a.clone()).collect()
            })
            .unwrap_or_default()
            .join(".")
    }

    /// The snapshot of the pages, with a note for each external supertype, since the members it
    /// gives are not in the input.
    pub(crate) fn snapshot(&self) -> Snapshot {
        let symbols: Vec<Symbol> = self.pages.iter().flat_map(|page| self.page(page)).collect();
        let supertypes = symbols
            .iter()
            .flat_map(|s| s.supertypes.iter().map(move |st| (s, st)));
        let external = supertypes.filter(|(_, st)| st.ty.origin == Origin::External);
        let notes = external.map(|(s, st)| Unresolved {
            symbol: Some(s.id.clone()),
            reason: format!(
                "inherited members from external supertype {} are not listed",
                st.ty.text
            ),
        });
        SnapshotBuilder::new("java", self.types.package())
            .source(SourceInfo {
                tool: "javadoc-html".into(),
                tool_version: None,
                format_version: None,
            })
            .notes(notes.collect::<Vec<_>>())
            .symbols(symbols.into_iter().map(|s| self.omits(s)))
            .build()
    }

    /// The symbols of one page: its type, then its members.
    fn page(&self, page: &ClassPage) -> Vec<Symbol> {
        let (id, scope) = (page.id(), self.scope(page.id()));
        let (superclass, interfaces, permits) = page.heritage();
        let relation = ["implements", "extends"][usize::from(page.kind() == "INTERFACE")];
        let explicit = superclass.iter().filter(|sc| {
            !matches!(sc.as_str(), "java.lang.Object" | "java.lang.Record")
                && !sc.starts_with("java.lang.Enum<")
        });
        let supertypes = (explicit.map(|sc| ("extends", sc)))
            .chain(interfaces.iter().map(|i| (relation, i)))
            .map(|(relation, text)| Supertype {
                relation: relation.into(),
                ty: self.types.parse(text, &scope, false),
            });
        let kind = match page.kind() {
            "ENUM" => Kind::Enum,
            "INTERFACE" => Kind::Interface,
            "ANNOTATION_TYPE" => Kind::Annotation,
            _ => Kind::Class,
        };
        let (modifiers, symbol) = (page.modifiers(), Symbol::new(id, kind, Self::simple(id)));
        let outer = id.rsplit_once('.').map(|(outer, _)| outer.to_string());
        let (location, derived) = page.location();
        let symbol = Symbol {
            parent: outer.filter(|outer| page.nested() && self.params.contains_key(outer)),
            location: Some(location),
            type_params: self.type_params(page.decl(), &scope),
            supertypes: supertypes.collect(),
            ..self.declared(page.decl(), &modifiers, symbol)
        };
        let nesting = ["TOP_LEVEL", "MEMBER"];
        let ext = Ext::new()
            .text("java_kind", page.kind().to_lowercase())
            .text("kind", page.kind())
            .text("nesting", nesting[usize::from(page.nested())])
            .texts("modifiers", modifiers)
            .text_opt("superclass", superclass)
            .when(!permits.is_empty(), "permits", permits.into())
            .flag("location.derived", derived);
        let members = (0..page.members().len()).map(|at| self.member(page, at, &scope));
        std::iter::once(ext.apply(symbol)).chain(members).collect()
    }

    /// The symbol of the member at `at`, with its own type parameters in scope. An enum constant
    /// carries its position among the enum constants.
    fn member(&self, page: &ClassPage, at: usize, scope: &Scope) -> Symbol {
        let (members, parent) = (page.members(), page.id());
        let item = members[at];
        let own = item.type_params();
        let names: Vec<&str> = own.iter().map(|(name, _)| name.as_str()).collect();
        let scope = scope.joined(&Scope::of_names(&names));
        let (modifiers, params) = (page.member_modifiers(item), item.params());
        let constant = (self.constants.as_ref())
            .filter(|_| item.kind() == "FIELD")
            .and_then(|c| c.get(&format!("{parent}.{}", item.name())));
        let has = |word: &str| modifiers.iter().any(|m| m == word);
        let kind = match item.kind() {
            "CONSTRUCTOR" => Kind::Constructor,
            "METHOD" => Kind::Method,
            "ENUM_CONSTANT" => Kind::EnumCase,
            "RECORD_COMPONENT" => Kind::Property,
            _ if constant.is_some() && has("static") && has("final") => Kind::Constant,
            _ => Kind::Field,
        };
        let erased: Vec<String> = params.iter().map(|p| Types::erase(&p.ty)).collect();
        let id = match item.is_callable() {
            true => format!("{parent}#{}({})", item.name(), erased.join(",")),
            false => format!("{parent}#{}", item.name()),
        };
        let name = match kind {
            Kind::Constructor => Self::simple(parent),
            _ => item.name(),
        };
        let nullable = item.nullable();
        let (location, derived) = page.member_location(item);
        let symbol = Symbol {
            parent: Some(parent.to_string()),
            location: Some(location),
            signature: (item.is_callable()).then(|| self.signature(item, &params, &scope)),
            type_params: self.type_params(item, &scope),
            ty: item.ty().map(|ty| self.types.parse(&ty, &scope, nullable)),
            value: match item.is_callable() {
                true => item.doc().default(),
                false => constant.map(String::from),
            },
            ..self.declared(item, &modifiers, Symbol::new(id, kind, name))
        };
        let enumerated = |m: &&Item<'_>| m.kind() == "ENUM_CONSTANT";
        let ordinal = members[..at].iter().filter(enumerated).count();
        let marked: BTreeMap<&str, &Vec<String>> = (params.iter())
            .filter(|p| !p.annotations.is_empty())
            .map(|p| (p.name.as_str(), &p.annotations))
            .collect();
        Ext::new()
            .text("kind", item.kind())
            .texts("modifiers", modifiers)
            .text_opt("returnType", item.result())
            .flag("varArgs", params.iter().any(|p| p.variadic))
            .flag("record_component", item.kind() == "RECORD_COMPONENT")
            .when(enumerated(&&item), "ordinal", ordinal.into())
            .when(!marked.is_empty(), "param_annotations", json!(marked))
            .flag("location.derived", derived)
            .apply(symbol)
    }

    /// The parts every declaration shares, set on `symbol`: the visibility, which the first of
    /// the ordered modifiers gives, the other modifiers, deprecation, the internal flag, docs and
    /// annotations.
    fn declared(&self, item: Item<'_>, modifiers: &[String], symbol: Symbol) -> Symbol {
        let (annotations, doc) = (item.annotations(), item.doc());
        let docs = doc.comment();
        let deprecation = annotations
            .iter()
            .find(|a| a.starts_with("@java.lang.Deprecated"));
        let hidden = |m: &&String| !matches!(m.as_str(), "public" | "protected" | "private");
        let argument = |key: &str| deprecation.and_then(|a| Types::argument(a, key));
        Symbol {
            visibility: match modifiers.first().map(String::as_str) {
                Some("public") => Visibility::Public,
                Some("protected") => Visibility::Protected,
                Some("private") => Visibility::Private,
                _ => Visibility::Internal,
            },
            modifiers: modifiers.iter().filter(hidden).cloned().collect(),
            deprecated: (doc.deprecated() || deprecation.is_some()).then(|| Deprecation {
                message: doc.message().map(String::from),
                since: argument("since"),
                for_removal: argument("forRemoval").is_some_and(|value| value == "true"),
            }),
            internal: Types::named(&annotations, "Internal")
                || docs.as_deref().is_some_and(|d| {
                    d.lines()
                        .any(|line| matches!(line.trim(), "@hidden" | "@internal"))
                }),
            docs,
            annotations,
            ..symbol
        }
    }

    /// The signature of a method or constructor: its parameters, the last one variadic when one
    /// is written `T...`, its result unless it is a constructor, and its exceptions.
    fn signature(&self, item: Item<'_>, params: &[Parameter], scope: &Scope) -> Signature {
        let var_args = params.iter().any(|p| p.variadic);
        let param = |(at, p): (usize, &Parameter)| {
            let (variadic, nullable) = (var_args && at + 1 == params.len(), p.nullable());
            Param {
                name: p.name.clone(),
                kind: [ParamKind::Positional, ParamKind::Variadic][usize::from(variadic)],
                ty: Some(self.types.parse(&p.ty, scope, nullable)),
                optional: variadic,
                default: None,
            }
        };
        let nullable = item.nullable();
        Signature {
            params: params.iter().enumerate().map(param).collect(),
            returns: (item.result())
                .filter(|_| item.kind() == "METHOD")
                .map(|result| self.types.parse(&result, scope, nullable)),
            throws: (item.throws().iter())
                .map(|t| self.types.parse(t, scope, false))
                .collect(),
        }
    }

    /// The type parameters a declaration declares, without the implicit `java.lang.Object` bound.
    fn type_params(&self, item: Item<'_>, scope: &Scope) -> Vec<TypeParam> {
        let params = item.type_params().into_iter();
        params
            .map(|(name, bounds)| TypeParam {
                name,
                bounds: (bounds.iter().filter(|b| *b != "java.lang.Object"))
                    .map(|bound| self.types.parse(bound, scope, false))
                    .collect(),
                variance: None,
                default: None,
            })
            .collect()
    }

    /// The scope of a type: its own type parameters and those of each enclosing type.
    fn scope(&self, id: &str) -> Scope {
        let ids = successors(Some(id), |id| id.rsplit_once('.').map(|(outer, _)| outer));
        let names = ids.filter_map(|id| self.params.get(id)).flatten();
        Scope::of_names(&names.map(String::as_str).collect::<Vec<_>>())
    }

    /// The symbol with its `html_omits` entry: what the HTML cannot give for it. `@hidden` and
    /// `@internal` are not rendered, parameter and undocumented annotations are not printed, a
    /// static final field has no value without a constants page, and a type printed by its simple
    /// name has no package.
    fn omits(&self, s: Symbol) -> Symbol {
        let callable = matches!(s.kind, Kind::Method | Kind::Constructor);
        let has_params = s.signature.as_ref().is_some_and(|g| !g.params.is_empty());
        let has = |word: &str| s.modifiers.iter().any(|m| m == word);
        let constant =
            s.kind == Kind::Field && self.constants.is_none() && has("static") && has("final");
        let types = s.signature.iter().flat_map(|g| {
            let params = g.params.iter().filter_map(|p| p.ty.as_ref());
            params.chain(g.returns.iter()).chain(g.throws.iter())
        });
        let typed = s.ty.iter().chain(types);
        let unlinked = (typed.chain(s.supertypes.iter().map(|st| &st.ty))).any(Self::unknown);
        let names: Vec<String> = ["internal_tags", "undocumented_annotations"]
            .into_iter()
            .chain(callable.then_some("synchronized_native"))
            .chain((callable && has_params).then_some("param_annotations"))
            .chain((s.kind == Kind::Enum).then_some("enum_sealed"))
            .chain(constant.then_some("constant_values"))
            .chain(unlinked.then_some("unlinked_type"))
            .map(String::from)
            .collect();
        Ext::new().texts("html_omits", names).apply(s)
    }

    /// Whether the type, or one of its arguments, has an unknown origin.
    fn unknown(t: &TypeRef) -> bool {
        t.origin == Origin::Unknown || t.args.iter().any(Self::unknown)
    }

    /// The last segment of a qualified name.
    fn simple(id: &str) -> &str {
        id.rsplit('.').next().unwrap_or(id)
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "convert.test.rs"]
mod tests;
