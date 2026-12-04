//! Builds the snapshot from the class records of the HTML that `javadoc -d` writes. The HTML input
//! notes what it cannot give in `ext["html_omits"]`.
//!
//! Decisions:
//! - Ids are built from names only: types use the qualified name (`com.x.Outer.Inner`), members
//!   use `Type#name(erasedParamTypes)`, fields, constants, enum constants and record components use
//!   `Type#name`. Generics are stripped from the parameter list so a generic-only change does not
//!   change identity.
//! - Nested types arrive as separate entries; `parent` is the enclosing type when `nesting` is
//!   `MEMBER` and the input declares it.
//! - Visibility is taken from the modifiers, and a member with no visibility word maps to
//!   `Internal`. Visibility words are removed from `modifiers`.
//! - Records map to `Kind::Class` with `ext.java_kind = "record"`; record components map to
//!   `Kind::Property`. Enum constants carry `ext.ordinal`.
//! - Implicit supertypes (`Object`, `Enum`, `Record`) are not reported. An external supertype is
//!   recorded as unresolved, since the input does not list the members it inherits.
//! - `static final` fields with a constant value become `Kind::Constant` with `value`.
//! - Type origin differs from the shared rules in three places, so Java keeps them here: an array
//!   takes the origin of its element, a wildcard takes the origin of its bound, and a `java.` or
//!   `jdk.` name is a builtin even when it is a type of the input.

use super::model::{Member, MemberKind, Modifier, Nesting, Type, TypeKind, TypeParameter};
use crate::base::convert::{Names, Scope, SnapshotBuilder, TypeSyntax};
use crate::model::{
    Deprecation, Kind, Origin, Param, ParamKind, Signature, Snapshot, SourceInfo, Supertype,
    Symbol, TypeParam, TypeRef, Unresolved, Visibility,
};
use std::collections::{BTreeMap, BTreeSet};
use std::iter::once;

/// The primitive types and `void`, which are builtins and never nullable.
const PRIMITIVES: &[&str] = &[
    "int", "long", "short", "byte", "char", "boolean", "float", "double", "void",
];

/// The type-text rules of Java: `.` separates qualified names, `<>` holds type arguments, `[]` is
/// the array suffix, and `java` and `jdk` are the standard-library roots.
const SYNTAX: TypeSyntax = TypeSyntax::new(".")
    .with_array("[]")
    .with_builtins(PRIMITIVES)
    .with_stdlib(&["java", "jdk"]);

/// The conversion of one input's class records into a snapshot.
pub(crate) struct Model<'a> {
    /// The class records of the input.
    types: &'a [Type],
    /// The ids the snapshot declares, with the package it analyses. Types under `java.` or `jdk.`
    /// are left out, so they resolve as builtins.
    names: Names,
    /// The qualified names of every type of the input, for the enclosing type of a nested type.
    classes: BTreeSet<String>,
    /// The type parameter names each type declares, keyed by qualified name.
    decl: BTreeMap<String, Vec<String>>,
}

impl<'a> Model<'a> {
    /// The model of the class records of one input.
    pub(crate) fn new(types: &'a [Type]) -> Self {
        let package = Self::common_package(types);
        let declared: Vec<String> = types
            .iter()
            .map(|t| t.qualified_name.clone())
            .filter(|name| !name.starts_with("java.") && !name.starts_with("jdk."))
            .collect();
        Self {
            types,
            names: Names::new(&package).with_declared(declared),
            classes: types.iter().map(|t| t.qualified_name.clone()).collect(),
            decl: types
                .iter()
                .map(|t| {
                    let vars = t.type_parameters.iter().map(|p| p.name.clone()).collect();
                    (t.qualified_name.clone(), vars)
                })
                .collect(),
        }
    }

    /// The snapshot of the input, built through the shared builder.
    pub(crate) fn snapshot(&self, source: SourceInfo) -> Snapshot {
        let (symbols, notes): (Vec<Vec<Symbol>>, Vec<Vec<Unresolved>>) =
            self.types.iter().map(|t| self.adapt_type(t)).unzip();
        SnapshotBuilder::new("java", self.names.package())
            .source(source)
            .symbols(symbols.into_iter().flatten())
            .notes(notes.into_iter().flatten())
            .build()
    }

    /// The longest package prefix every top-level type of the input shares.
    fn common_package(types: &[Type]) -> String {
        types
            .iter()
            .filter(|t| t.nesting != Nesting::Member)
            .map(|t| {
                Self::package_of(&t.qualified_name)
                    .split('.')
                    .filter(|segment| !segment.is_empty())
                    .map(String::from)
                    .collect::<Vec<String>>()
            })
            .reduce(|common, package| {
                common
                    .iter()
                    .zip(&package)
                    .take_while(|(a, b)| a == b)
                    .map(|(a, _)| a.clone())
                    .collect()
            })
            .unwrap_or_default()
            .join(".")
    }

    /// The package of a qualified name: the segments before the first one that starts with an
    /// uppercase letter.
    fn package_of(qualified_name: &str) -> String {
        qualified_name
            .split('.')
            .take_while(|segment| !segment.chars().next().is_some_and(char::is_uppercase))
            .collect::<Vec<_>>()
            .join(".")
    }

    /// The symbols of one type, the type first and then its members in declaration order, with
    /// the unresolved notes its supertypes raise.
    fn adapt_type(&self, t: &Type) -> (Vec<Symbol>, Vec<Unresolved>) {
        let id = t.qualified_name.clone();
        let kind = Self::kind_of(t.kind);
        let scope = self.type_scope(&id);
        let (supertypes, unresolved) = self.supertypes(t, kind, &scope, &id);
        let (visibility, modifiers) = Self::split_visibility(&t.modifiers);
        let symbol = Symbol {
            parent: self.nested_parent(t, &id),
            visibility,
            modifiers,
            type_params: self.type_params(&t.type_parameters, &scope),
            supertypes,
            deprecated: Self::deprecation(t.deprecated, &t.annotations, t.doc.as_deref()),
            internal: Self::is_internal(&t.annotations, t.doc.as_deref()),
            docs: t.doc.clone(),
            annotations: t.annotations.clone(),
            ..Symbol::new(id.clone(), kind, Self::simple_name(&id))
        };
        let symbol = t.ext().apply(symbol);
        let members =
            t.members.iter().enumerate().map(|(at, m)| {
                self.member_symbol(m, &id, &scope, Self::ordinal_of(&t.members, at))
            });
        (once(symbol).chain(members).collect(), unresolved)
    }

    /// The kind of symbol a type declares.
    fn kind_of(kind: TypeKind) -> Kind {
        match kind {
            TypeKind::Enum => Kind::Enum,
            TypeKind::Interface => Kind::Interface,
            TypeKind::AnnotationType => Kind::Annotation,
            TypeKind::Class | TypeKind::Record => Kind::Class,
        }
    }

    /// The last segment of a qualified name.
    fn simple_name(qualified_name: &str) -> String {
        qualified_name
            .rsplit('.')
            .next()
            .unwrap_or(qualified_name)
            .to_string()
    }

    /// The enclosing type of a nested type, when the input declares it.
    fn nested_parent(&self, t: &Type, id: &str) -> Option<String> {
        match t.nesting {
            Nesting::Member => id
                .rsplit_once('.')
                .map(|(outer, _)| outer.to_string())
                .filter(|outer| self.classes.contains(outer)),
            Nesting::TopLevel => None,
        }
    }

    /// The scope of a type: its own type parameters and those of each enclosing type in the input.
    fn type_scope(&self, qualified_name: &str) -> Scope {
        let vars = std::iter::successors(Some(qualified_name), |&name| {
            name.rsplit_once('.').map(|(outer, _)| outer)
        })
        .filter_map(|name| self.decl.get(name))
        .flatten()
        .cloned();
        Self::bare(vars)
    }

    /// A scope of type parameters that have no bounds, for the names alone.
    fn bare(names: impl IntoIterator<Item = String>) -> Scope {
        Scope::of(&Self::bare_params(names))
    }

    /// Type parameters with the given names and no bounds.
    fn bare_params(names: impl IntoIterator<Item = String>) -> Vec<TypeParam> {
        names
            .into_iter()
            .map(|name| TypeParam {
                name,
                bounds: vec![],
                variance: None,
                default: None,
            })
            .collect()
    }

    /// The position of an enum constant among the enum constants of its type, or `None` for any
    /// other member.
    fn ordinal_of(members: &[Member], at: usize) -> Option<usize> {
        (members[at].kind == MemberKind::EnumConstant).then(|| {
            members[..at]
                .iter()
                .filter(|m| m.kind == MemberKind::EnumConstant)
                .count()
        })
    }

    /// The supertypes of a type: its superclass unless it is implicit, then its interfaces. Each
    /// external supertype is recorded as unresolved.
    fn supertypes(
        &self,
        t: &Type,
        kind: Kind,
        scope: &Scope,
        id: &str,
    ) -> (Vec<Supertype>, Vec<Unresolved>) {
        let relation = if kind == Kind::Interface {
            "extends"
        } else {
            "implements"
        };
        let implicit = |sc: &str| {
            sc == "java.lang.Object"
                || sc == "java.lang.Record"
                || sc.starts_with("java.lang.Enum<")
        };
        let superclass = t
            .superclass
            .as_deref()
            .filter(|sc| !implicit(sc))
            .map(|sc| Supertype {
                relation: "extends".into(),
                ty: self.type_ref(sc, scope, false),
            });
        let interfaces = t.interfaces.iter().map(|i| Supertype {
            relation: relation.into(),
            ty: self.type_ref(i, scope, false),
        });
        let supertypes: Vec<Supertype> = superclass.into_iter().chain(interfaces).collect();
        let unresolved = supertypes
            .iter()
            .filter(|st| st.ty.origin == Origin::External)
            .map(|st| Unresolved {
                symbol: Some(id.to_string()),
                reason: format!(
                    "inherited members from external supertype {} are not listed",
                    st.ty.text
                ),
            })
            .collect();
        (supertypes, unresolved)
    }

    /// The symbol of one member. The member's own type parameters are in scope for its signature.
    fn member_symbol(
        &self,
        m: &Member,
        parent: &str,
        scope: &Scope,
        ordinal: Option<usize>,
    ) -> Symbol {
        let own = Self::bare_params(m.type_parameters.iter().map(|p| p.name.clone()));
        let scope = scope.extended(&own);
        let nullable = Self::has_nullable(&m.annotations);
        let (visibility, modifiers) = Self::split_visibility(&m.modifiers);
        let base = match m.kind {
            MemberKind::Method | MemberKind::Constructor => {
                self.method_symbol(m, parent, &scope, nullable)
            }
            MemberKind::Field | MemberKind::EnumConstant | MemberKind::RecordComponent => {
                self.field_symbol(m, parent, &scope, &modifiers, nullable)
            }
        };
        let symbol = Symbol {
            parent: Some(parent.to_string()),
            visibility,
            modifiers,
            deprecated: Self::deprecation(m.deprecated, &m.annotations, m.doc.as_deref()),
            internal: Self::is_internal(&m.annotations, m.doc.as_deref()),
            docs: m.doc.clone(),
            annotations: m.annotations.clone(),
            ..base
        };
        m.ext(ordinal).apply(symbol)
    }

    /// The symbol of a method or constructor: its id is built from the erased parameter types, and
    /// its signature holds the parameters, result and exceptions.
    fn method_symbol(&self, m: &Member, parent: &str, scope: &Scope, nullable: bool) -> Symbol {
        let is_constructor = m.kind == MemberKind::Constructor;
        let erased: Vec<String> = m.parameters.iter().map(|p| Self::erase(&p.ty)).collect();
        let count = m.parameters.len();
        let params: Vec<Param> = m
            .parameters
            .iter()
            .enumerate()
            .map(|(at, p)| {
                let variadic = m.var_args && at + 1 == count;
                Param {
                    name: p.name.clone(),
                    kind: if variadic {
                        ParamKind::Variadic
                    } else {
                        ParamKind::Positional
                    },
                    ty: Some(self.type_ref(&p.ty, scope, Self::has_nullable(&p.annotations))),
                    optional: variadic,
                    default: None,
                }
            })
            .collect();
        Symbol {
            signature: Some(Signature {
                params,
                returns: match (is_constructor, m.return_type.as_deref()) {
                    (false, Some(result)) => Some(self.type_ref(result, scope, nullable)),
                    _ => None,
                },
                throws: m
                    .throws
                    .iter()
                    .map(|t| self.type_ref(t, scope, false))
                    .collect(),
            }),
            type_params: self.type_params(&m.type_parameters, scope),
            value: m.default_value.clone(),
            ..Symbol::new(
                format!("{parent}#{}({})", m.name, erased.join(",")),
                if is_constructor {
                    Kind::Constructor
                } else {
                    Kind::Method
                },
                if is_constructor {
                    Self::simple_name(parent)
                } else {
                    m.name.clone()
                },
            )
        }
    }

    /// The symbol of a field, enum constant or record component. A static final field with a
    /// constant value is a constant.
    fn field_symbol(
        &self,
        m: &Member,
        parent: &str,
        scope: &Scope,
        modifiers: &[String],
        nullable: bool,
    ) -> Symbol {
        let kind = match m.kind {
            MemberKind::EnumConstant => Kind::EnumCase,
            MemberKind::RecordComponent => Kind::Property,
            _ if m.constant_value.is_some()
                && modifiers.iter().any(|w| w == "static")
                && modifiers.iter().any(|w| w == "final") =>
            {
                Kind::Constant
            }
            _ => Kind::Field,
        };
        Symbol {
            ty: m.ty.as_deref().map(|t| self.type_ref(t, scope, nullable)),
            value: m.constant_value.clone(),
            ..Symbol::new(format!("{parent}#{}", m.name), kind, m.name.clone())
        }
    }

    /// The type parameters with their bounds, leaving out the implicit `java.lang.Object` bound.
    fn type_params(&self, ps: &[TypeParameter], scope: &Scope) -> Vec<TypeParam> {
        ps.iter()
            .map(|p| TypeParam {
                name: p.name.clone(),
                bounds: p
                    .bounds
                    .iter()
                    .filter(|bound| bound.as_str() != "java.lang.Object")
                    .map(|bound| self.type_ref(bound, scope, false))
                    .collect(),
                variance: None,
                default: None,
            })
            .collect()
    }

    /// The visibility the modifiers give, and the modifier words that are not visibility words.
    fn split_visibility(modifiers: &[Modifier]) -> (Visibility, Vec<String>) {
        let visibility = if modifiers.contains(&Modifier::Public) {
            Visibility::Public
        } else if modifiers.contains(&Modifier::Protected) {
            Visibility::Protected
        } else if modifiers.contains(&Modifier::Private) {
            Visibility::Private
        } else {
            Visibility::Internal
        };
        let rest = modifiers
            .iter()
            .filter(|m| !m.is_visibility())
            .map(|m| m.word().to_string())
            .collect();
        (visibility, rest)
    }

    /// The simple name of an annotation, without its argument list.
    fn annotation_name(annotation: &str) -> &str {
        annotation.split('(').next().unwrap_or("")
    }

    /// Whether the symbol is marked internal: an annotation whose name ends in `Internal`, or an
    /// `@hidden` or `@internal` doc tag.
    fn is_internal(annotations: &[String], doc: Option<&str>) -> bool {
        annotations
            .iter()
            .any(|a| Self::annotation_name(a).ends_with("Internal"))
            || doc.is_some_and(|d| {
                d.lines()
                    .any(|line| matches!(line.trim(), "@hidden" | "@internal"))
            })
    }

    /// Whether an annotation whose name ends in `Nullable` is among the annotations.
    fn has_nullable(annotations: &[String]) -> bool {
        annotations
            .iter()
            .any(|a| Self::annotation_name(a).ends_with("Nullable"))
    }

    /// The deprecation of a declaration, from its flag, its `@Deprecated` annotation and its
    /// `@deprecated` doc tag. `None` when it is not deprecated.
    fn deprecation(
        flagged: bool,
        annotations: &[String],
        doc: Option<&str>,
    ) -> Option<Deprecation> {
        let annotation = annotations
            .iter()
            .find(|a| a.starts_with("@java.lang.Deprecated"));
        (flagged || annotation.is_some()).then(|| Deprecation {
            message: doc
                .and_then(|d| Self::doc_tag(d, "@deprecated"))
                .filter(|message| !message.is_empty()),
            since: annotation.and_then(|a| Self::annotation_arg(a, "since")),
            for_removal: annotation
                .and_then(|a| Self::annotation_arg(a, "forRemoval"))
                .is_some_and(|value| value == "true"),
        })
    }

    /// The text of a doc tag: the rest of its line, then each following non-empty line up to the
    /// next tag. `None` when the doc has no such tag.
    fn doc_tag(doc: &str, tag: &str) -> Option<String> {
        let lines: Vec<&str> = doc.lines().map(str::trim).collect();
        let start = lines.iter().position(|line| line.starts_with(tag))?;
        let first = lines[start][tag.len()..].trim();
        Some(
            lines[start + 1..]
                .iter()
                .take_while(|line| !line.starts_with('@'))
                .filter(|line| !line.is_empty())
                .fold(first.to_string(), |text, line| format!("{text} {line}")),
        )
    }

    /// The value of one named argument of an annotation, with its quotes removed.
    fn annotation_arg(annotation: &str, key: &str) -> Option<String> {
        let start = annotation.find(&format!("{key}="))? + key.len() + 1;
        let rest = &annotation[start..];
        let end = rest.find([',', ')']).unwrap_or(rest.len());
        Some(rest[..end].trim().trim_matches('"').to_string())
    }

    /// Reads type text into a type reference. Nullability is `true` under `@Nullable`, `false` for
    /// a primitive that is not an array, and otherwise unknown.
    fn type_ref(&self, raw: &str, scope: &Scope, nullable: bool) -> TypeRef {
        let text = raw.split_whitespace().collect::<Vec<_>>().join(" ");
        let base = text.trim_end_matches("[]");
        let nullable = if nullable {
            Some(true)
        } else if PRIMITIVES.contains(&base) && base != "void" && base == text {
            Some(false)
        } else {
            None
        };
        TypeRef {
            nullable,
            ..self.reference(&text, scope)
        }
    }

    /// Reads one type as written. An array takes the origin of its element, a wildcard the origin
    /// of its bound, and a generic type the origin of its base name with its arguments read in
    /// turn. A plain name goes through the shared syntax.
    fn reference(&self, text: &str, scope: &Scope) -> TypeRef {
        if let Some(element) = text.strip_suffix("[]") {
            let e = self.reference(element, scope);
            return TypeRef {
                origin: e.origin,
                target: e.target,
                args: e.args,
                ..TypeRef::text(text)
            };
        }
        if text.starts_with('?') {
            return match text
                .split_once(" extends ")
                .or_else(|| text.split_once(" super "))
            {
                Some((_, bound)) => {
                    let a = self.reference(bound, scope);
                    TypeRef {
                        origin: a.origin,
                        args: vec![a],
                        ..TypeRef::text(text)
                    }
                }
                None => TypeRef::text(text),
            };
        }
        match text.find('<') {
            Some(open) if text.ends_with('>') => {
                let base = SYNTAX.parse(&text[..open], scope, &self.names);
                TypeRef {
                    origin: base.origin,
                    target: base.target,
                    args: SYNTAX
                        .split_top(&text[open + 1..text.len() - 1], ',')
                        .into_iter()
                        .map(|arg| self.reference(arg, scope))
                        .collect(),
                    ..TypeRef::text(text)
                }
            }
            _ => SYNTAX.parse(text, scope, &self.names),
        }
    }

    /// The type with its type arguments and whitespace removed: `Map<K, V>[]` reads as `Map[]`.
    fn erase(text: &str) -> String {
        text.chars()
            .fold((0i32, String::new()), |(depth, out), c| match c {
                '<' => (depth + 1, out),
                '>' => (depth - 1, out),
                c if depth == 0 && !c.is_whitespace() => (depth, format!("{out}{c}")),
                _ => (depth, out),
            })
            .1
    }
}

#[cfg(test)]
#[path = "convert.test.rs"]
mod tests;
