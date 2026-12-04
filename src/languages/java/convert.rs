//! Builds the snapshot from the class records of the HTML that `javadoc -d` writes
//! ([`adapt_html`](super::parser::adapt_html)). The HTML input notes what it cannot give in
//! `ext["html_omits"]`.
//!
//! Decisions:
//! - Ids are built from names only: types use the qualified name (`com.x.Outer.Inner`), members
//!   use `Type#name(erasedParamTypes)`, fields/constants/enum constants/record components use
//!   `Type#name`. Generics are stripped from the parameter list so a generic-only change does not
//!   change identity.
//! - Nested types arrive as separate entries; `parent` is the enclosing type (qualified name minus
//!   its last segment) when `nesting` is `MEMBER`.
//! - Visibility is taken from the modifiers: `public`/`protected`/`private` map directly and a
//!   member with no visibility word (package-private) maps to `Internal`. Visibility words are
//!   removed from `modifiers`.
//! - Records map to `Kind::Class` with `ext.java_kind = "record"`; record components map to
//!   `Kind::Property` with `ext.record_component = true`. Enum constants carry `ext.ordinal`.
//! - Implicit supertypes (`Object`, `Enum`, `Record`) are not reported; `permits` goes to `ext`.
//!   A sole `java.lang.Object` type-parameter bound is dropped as implicit.
//! - `static final` fields with a constant value become `Kind::Constant` with `value`.
//! - Annotation element defaults are stored in `value`.
//! - `deprecated` is built from the flag, `@Deprecated(since, forRemoval)` and the `@deprecated`
//!   doc tag (message). `internal` is set for an `@...Internal` annotation or an `@hidden` /
//!   `@internal` doc tag.
//! - Parameter annotations have no slot and go to `ext.param_annotations`; `@Nullable` sets
//!   `TypeRef.nullable`, primitives are non-nullable.
//! - Type origin: a type variable in scope (declared by the symbol, an enclosing type, or the
//!   enclosing method) is `TypeParam` with no `target`; primitives and `java.*`/`jdk.*` are
//!   Builtin; names in the dump are Internal (with `target`); qualified names under the analysed
//!   package that the dump does not list are Internal without `target` (the dump may be a subset);
//!   other qualified names are External; bare names that are not in scope stay Unknown.
//! - Inherited members are NOT flattened (the tool lists declared members only and most supertypes
//!   are external); each type with a non-JDK external supertype is recorded in `unresolved`.
//! - `package` is the longest common package prefix of the top-level types.

use super::ext;
use super::model::{Member, MemberKind, Modifier, Nesting, Type, TypeKind, TypeParameter};
use crate::model::{
    Deprecation, Kind, Origin, Param, ParamKind, SCHEMA_VERSION, Signature, Snapshot, SourceInfo,
    Supertype, Symbol, TypeParam, TypeRef, Unresolved, Visibility,
};
use std::collections::{BTreeMap, BTreeSet};
use std::iter::once;
use std::ops::ControlFlow::{Break, Continue};

/// The primitive types and `void`, which are builtins and never nullable.
const PRIMITIVES: &[&str] = &[
    "int", "long", "short", "byte", "char", "boolean", "float", "double", "void",
];

/// The names the snapshot resolves types against.
struct Names {
    /// Qualified names of every type in the input.
    types: BTreeSet<String>,
    /// The root namespace of the analysed package; qualified names under it are Internal.
    package: String,
    /// The type parameter names each type of the input declares, keyed by qualified name.
    decl: BTreeMap<String, Vec<String>>,
}

/// The names in scope at one position: the names of the input, and the type variables the
/// position sees.
struct Scope<'a> {
    /// The names of the input.
    names: &'a Names,
    /// The type variables in scope: those of the symbol, of its enclosing types and of its method.
    vars: Vec<String>,
}

/// Builds the snapshot from the class records of one input.
pub(crate) fn snapshot(types: &[Type], source: SourceInfo) -> Snapshot {
    let names = Names {
        types: types.iter().map(|t| t.qualified_name.clone()).collect(),
        package: common_package(types),
        decl: types
            .iter()
            .map(|t| {
                let vars = t.type_parameters.iter().map(|p| p.name.clone()).collect();
                (t.qualified_name.clone(), vars)
            })
            .collect(),
    };
    let (symbols, unresolved): (Vec<Vec<Symbol>>, Vec<Vec<Unresolved>>) =
        types.iter().map(|t| adapt_type(t, &names)).unzip();
    Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "java".into(),
        package: names.package,
        source,
        symbols: ordered_by(symbols.into_iter().flatten().map(|s| (s.id.clone(), s))),
        unresolved: ordered_by(
            unresolved
                .into_iter()
                .flatten()
                .map(|u| ((u.symbol.clone(), u.reason.clone()), u)),
        ),
    }
}

/// The items in key order, with equal keys kept in their original order. This is the stable sort
/// the snapshot needs, built from each key with the item's position.
fn ordered_by<K: Ord, T>(items: impl IntoIterator<Item = (K, T)>) -> Vec<T> {
    items
        .into_iter()
        .enumerate()
        .map(|(at, (key, item))| ((key, at), item))
        .collect::<BTreeMap<_, _>>()
        .into_values()
        .collect()
}

/// The longest package prefix every top-level type of the input shares.
fn common_package(types: &[Type]) -> String {
    types
        .iter()
        .filter(|t| t.nesting != Nesting::Member)
        .map(|t| {
            package_of(&t.qualified_name)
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

/// The symbols of one type: the type first, then its members in declaration order, with the
/// unresolved entries its supertypes raise.
fn adapt_type(t: &Type, names: &Names) -> (Vec<Symbol>, Vec<Unresolved>) {
    let id = t.qualified_name.clone();
    let kind = kind_of(t.kind);
    let scope = Scope {
        names,
        vars: scope_vars(&id, &names.decl),
    };
    let (supertypes, unresolved) = supertypes(t, kind, &scope, &id);
    let (visibility, modifiers) = split_visibility(&t.modifiers);
    let symbol = Symbol {
        parent: nested_parent(t, &id, names),
        visibility,
        modifiers,
        type_params: type_params(&t.type_parameters, &scope),
        supertypes,
        deprecated: deprecation(t.deprecated, &t.annotations, t.doc.as_deref()),
        internal: is_internal(&t.annotations, t.doc.as_deref()),
        docs: t.doc.clone(),
        annotations: t.annotations.clone(),
        ext: ext::of_type(t),
        ..Symbol::new(id.clone(), kind, simple_name(&id))
    };
    let members = t
        .members
        .iter()
        .enumerate()
        .map(|(at, m)| member_symbol(m, &id, &scope, ordinal_of(&t.members, at)));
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
fn nested_parent(t: &Type, id: &str, names: &Names) -> Option<String> {
    match t.nesting {
        Nesting::Member => id
            .rsplit_once('.')
            .map(|(outer, _)| outer.to_string())
            .filter(|outer| names.types.contains(outer)),
        Nesting::TopLevel => None,
    }
}

/// The type variables in scope for a type: its own, and those of every enclosing type in the input.
fn scope_vars(qualified_name: &str, decl: &BTreeMap<String, Vec<String>>) -> Vec<String> {
    std::iter::successors(Some(qualified_name), |&name| {
        name.rsplit_once('.').map(|(outer, _)| outer)
    })
    .filter_map(|name| decl.get(name))
    .flatten()
    .cloned()
    .collect()
}

/// The position of an enum constant among the enum constants of its type, or `None` for any other
/// member.
fn ordinal_of(members: &[Member], at: usize) -> Option<usize> {
    (members[at].kind == MemberKind::EnumConstant).then(|| {
        members[..at]
            .iter()
            .filter(|m| m.kind == MemberKind::EnumConstant)
            .count()
    })
}

/// The supertypes of a type: its superclass unless it is implicit, then its interfaces. Each
/// external supertype is recorded as unresolved, since the input does not list the members it
/// inherits.
fn supertypes(
    t: &Type,
    kind: Kind,
    scope: &Scope<'_>,
    id: &str,
) -> (Vec<Supertype>, Vec<Unresolved>) {
    let relation = if kind == Kind::Interface {
        "extends"
    } else {
        "implements"
    };
    let implicit = |sc: &str| {
        sc == "java.lang.Object" || sc == "java.lang.Record" || sc.starts_with("java.lang.Enum<")
    };
    let superclass = t
        .superclass
        .as_deref()
        .filter(|sc| !implicit(sc))
        .map(|sc| Supertype {
            relation: "extends".into(),
            ty: parse_type(sc, scope, false),
        });
    let interfaces = t.interfaces.iter().map(|i| Supertype {
        relation: relation.into(),
        ty: parse_type(i, scope, false),
    });
    let supertypes: Vec<Supertype> = superclass.into_iter().chain(interfaces).collect();
    let unresolved: Vec<Unresolved> = supertypes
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
fn member_symbol(m: &Member, parent: &str, scope: &Scope<'_>, ordinal: Option<usize>) -> Symbol {
    let scope = Scope {
        names: scope.names,
        vars: scope
            .vars
            .iter()
            .cloned()
            .chain(m.type_parameters.iter().map(|p| p.name.clone()))
            .collect(),
    };
    let nullable = has_nullable(&m.annotations);
    let (visibility, modifiers) = split_visibility(&m.modifiers);
    let base = match m.kind {
        MemberKind::Method | MemberKind::Constructor => method_symbol(m, parent, &scope, nullable),
        MemberKind::Field | MemberKind::EnumConstant | MemberKind::RecordComponent => {
            field_symbol(m, parent, &scope, &modifiers, nullable)
        }
    };
    Symbol {
        parent: Some(parent.to_string()),
        visibility,
        modifiers,
        deprecated: deprecation(m.deprecated, &m.annotations, m.doc.as_deref()),
        internal: is_internal(&m.annotations, m.doc.as_deref()),
        docs: m.doc.clone(),
        annotations: m.annotations.clone(),
        ext: ext::of_member(m, ordinal),
        ..base
    }
}

/// The symbol of a method or constructor: its id is built from the erased parameter types, and its
/// signature holds the parameters, result and exceptions.
fn method_symbol(m: &Member, parent: &str, scope: &Scope<'_>, nullable: bool) -> Symbol {
    let is_constructor = m.kind == MemberKind::Constructor;
    let erased: Vec<String> = m.parameters.iter().map(|p| erase(&p.ty)).collect();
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
                ty: Some(parse_type(&p.ty, scope, has_nullable(&p.annotations))),
                optional: variadic,
                default: None,
            }
        })
        .collect();
    Symbol {
        signature: Some(Signature {
            params,
            returns: match (is_constructor, m.return_type.as_deref()) {
                (false, Some(result)) => Some(parse_type(result, scope, nullable)),
                _ => None,
            },
            throws: m
                .throws
                .iter()
                .map(|t| parse_type(t, scope, false))
                .collect(),
        }),
        type_params: type_params(&m.type_parameters, scope),
        value: m.default_value.clone(),
        ..Symbol::new(
            format!("{parent}#{}({})", m.name, erased.join(",")),
            if is_constructor {
                Kind::Constructor
            } else {
                Kind::Method
            },
            if is_constructor {
                simple_name(parent)
            } else {
                m.name.clone()
            },
        )
    }
}

/// The symbol of a field, enum constant or record component. A static final field with a constant
/// value is a constant.
fn field_symbol(
    m: &Member,
    parent: &str,
    scope: &Scope<'_>,
    modifiers: &[String],
    nullable: bool,
) -> Symbol {
    let kind = match m.kind {
        MemberKind::EnumConstant => Kind::EnumCase,
        MemberKind::RecordComponent => Kind::Property,
        _ if m.constant_value.is_some()
            && has_word(modifiers, "static")
            && has_word(modifiers, "final") =>
        {
            Kind::Constant
        }
        _ => Kind::Field,
    };
    Symbol {
        ty: m.ty.as_deref().map(|t| parse_type(t, scope, nullable)),
        value: m.constant_value.clone(),
        ..Symbol::new(format!("{parent}#{}", m.name), kind, m.name.clone())
    }
}

/// The type parameters with their bounds, leaving out the implicit `java.lang.Object` bound.
fn type_params(ps: &[TypeParameter], scope: &Scope<'_>) -> Vec<TypeParam> {
    ps.iter()
        .map(|p| TypeParam {
            name: p.name.clone(),
            bounds: p
                .bounds
                .iter()
                .filter(|bound| bound.as_str() != "java.lang.Object")
                .map(|bound| parse_type(bound, scope, false))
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
        .any(|a| annotation_name(a).ends_with("Internal"))
        || doc.is_some_and(|d| {
            d.lines()
                .any(|line| matches!(line.trim(), "@hidden" | "@internal"))
        })
}

/// Whether an annotation whose name ends in `Nullable` is among the annotations.
fn has_nullable(annotations: &[String]) -> bool {
    annotations
        .iter()
        .any(|a| annotation_name(a).ends_with("Nullable"))
}

/// Whether the modifier words include the word.
fn has_word(modifiers: &[String], word: &str) -> bool {
    modifiers.iter().any(|m| m == word)
}

/// The deprecation of a declaration, from its flag, its `@Deprecated` annotation and its
/// `@deprecated` doc tag. `None` when it is not deprecated.
fn deprecation(flagged: bool, annotations: &[String], doc: Option<&str>) -> Option<Deprecation> {
    let annotation = annotations
        .iter()
        .find(|a| a.starts_with("@java.lang.Deprecated"));
    (flagged || annotation.is_some()).then(|| Deprecation {
        message: doc
            .and_then(|d| doc_tag(d, "@deprecated"))
            .filter(|message| !message.is_empty()),
        since: annotation.and_then(|a| annotation_arg(a, "since")),
        for_removal: annotation
            .and_then(|a| annotation_arg(a, "forRemoval"))
            .is_some_and(|value| value == "true"),
    })
}

/// The text of a doc tag: the rest of its line, then each following non-empty line up to the next
/// tag. `None` when the doc has no such tag.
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

/// Reads type text into a type reference. Nullability is `true` under `@Nullable`, `false` for a
/// primitive that is not an array, and otherwise unknown.
fn parse_type(raw: &str, scope: &Scope<'_>, nullable: bool) -> TypeRef {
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
        ..parse_inner(&text, scope)
    }
}

/// Reads one type as written. An array or a wildcard takes the origin of its element or bound, and
/// a generic type takes the origin of its base name with its arguments read in turn.
fn parse_inner(text: &str, scope: &Scope<'_>) -> TypeRef {
    let plain = TypeRef::text(text);
    if let Some(element) = text.strip_suffix("[]") {
        let e = parse_inner(element, scope);
        return TypeRef {
            origin: e.origin,
            target: e.target,
            args: e.args,
            ..plain
        };
    }
    if text.starts_with('?') {
        return match text
            .split_once(" extends ")
            .or_else(|| text.split_once(" super "))
        {
            Some((_, bound)) => {
                let a = parse_inner(bound, scope);
                TypeRef {
                    origin: a.origin,
                    args: vec![a],
                    ..plain
                }
            }
            None => plain,
        };
    }
    let (base, args): (&str, Vec<TypeRef>) = match text.find('<') {
        Some(open) if text.ends_with('>') => (
            &text[..open],
            split_top(&text[open + 1..text.len() - 1])
                .into_iter()
                .map(|arg| parse_inner(arg, scope))
                .collect(),
        ),
        _ => (text, Vec::new()),
    };
    let (origin, target) = origin_of(base, scope);
    TypeRef {
        origin,
        target,
        args,
        ..plain
    }
}

/// The origin of a base type name, and its target when it names a type of the input. A type
/// variable in scope, a builtin, a type of the input, a name under the analysed package and a
/// qualified name from a dependency are each told apart; a bare name that is none of these stays
/// unknown.
fn origin_of(base: &str, scope: &Scope<'_>) -> (Origin, Option<String>) {
    let own_package =
        !scope.names.package.is_empty() && base.starts_with(&format!("{}.", scope.names.package));
    if scope.vars.iter().any(|v| v == base) {
        (Origin::TypeParam, None)
    } else if PRIMITIVES.contains(&base) || base.starts_with("java.") || base.starts_with("jdk.") {
        (Origin::Builtin, None)
    } else if scope.names.types.contains(base) {
        (Origin::Internal, Some(base.to_string()))
    } else if own_package {
        (Origin::Internal, None)
    } else if base.contains('.') {
        (Origin::External, None)
    } else {
        (Origin::Unknown, None)
    }
}

/// Splits generic arguments at each comma outside `<>`. Each part is trimmed, and empty parts are
/// kept.
fn split_top(text: &str) -> Vec<&str> {
    match first_top_comma(text) {
        Some(at) => once(text[..at].trim())
            .chain(split_top(&text[at + 1..]))
            .collect(),
        None => vec![text.trim()],
    }
}

/// The byte offset of the first comma outside `<>`.
fn first_top_comma(text: &str) -> Option<usize> {
    match text
        .char_indices()
        .try_fold(0i32, |depth, (at, c)| match c {
            '<' => Continue(depth + 1),
            '>' => Continue(depth - 1),
            ',' if depth == 0 => Break(at),
            _ => Continue(depth),
        }) {
        Break(at) => Some(at),
        Continue(_) => None,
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

#[cfg(test)]
#[path = "convert.test.rs"]
mod tests;
